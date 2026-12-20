//! `waste-db`: how many bytes of each crate's latest version are waste, one row per crate in a sqlite file.
//!
//! Rows are committed in batches and a crate is skipped when its row already covers its latest
//! version and the current report logic, so an interrupted run resumes where it stopped.

use crate::engine::stage::db_download;
use crate::engine::work::cpubound;
use crate::model::{self, db_dump};
pub use crate::persistence::Db;
use crate::persistence::{key_value_iter, new_key_value_query_old_to_new};
use crate::{Error, Result, utils::parse_semver};
use criner_waste_report::{Report, TarPackage};
use rusqlite::{Connection, params};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

const SCHEMA_VERSION: i64 = 1;
/// Crates measured in parallel, and committed together.
const BATCH: usize = 8;
const CRATE_FILES_URL: &str = "https://static.crates.io/crates";

pub struct Options {
    /// A crates.io db-dump tarball to ingest first.
    pub db_dump: Option<PathBuf>,
    /// Only look at this many crates, the most downloaded first.
    pub limit: Option<usize>,
    /// Sent in the User-Agent of every request, as crates.io asks of bots: https://crates.io/data-access
    pub contact: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Waste {
    total_bytes: u64,
    total_files: u64,
    waste_bytes: u64,
    wasted_files: u64,
}

/// The latest version of a crate that is still to be measured.
struct Todo<'a> {
    name: &'a str,
    version: &'a str,
    downloads_per_month: Option<u64>,
    crate_size_bytes: Option<u32>,
}

type Measure<'a> = dyn Fn(&str, &str) -> Result<Waste> + Sync + 'a;

pub fn run_blocking(db: Db, output: &Path, options: Options) -> Result<()> {
    if let Some(dump) = options.db_dump {
        let progress = prodash::tree::Root::new().add_child("db-dump ingest");
        db_download::extract_and_ingest(db.clone(), progress, dump)?;
    }
    let crates = crates_by_downloads(&db)?;
    let client = reqwest::blocking::Client::builder()
        .user_agent(format!(
            "criner/{} (+https://github.com/the-lean-crate/criner; contact: {})",
            env!("CARGO_PKG_VERSION"),
            options.contact
        ))
        .gzip(true)
        .build()?;
    let bin_glob = globset::Glob::new("src/bin/*.rs")
        .expect("valid statically known glob")
        .compile_matcher();
    compute(&mut open(output)?, &crates, options.limit, &|name, version| {
        download_and_measure(&client, &bin_glob, name, version)
    })
}

fn crates_by_downloads(db: &Db) -> Result<Vec<db_dump::Crate>> {
    let connection = db.open_connection()?;
    let connection = connection.lock();
    let mut statement = new_key_value_query_old_to_new("'crates.io-crate'", &connection)?;
    let mut crates = key_value_iter::<db_dump::Crate>(&mut statement)?
        .map(|entry| entry.map(|(_name, krate)| krate))
        .collect::<Result<Vec<_>>>()?;
    crates.sort_by_key(|krate| std::cmp::Reverse(krate.downloads));
    Ok(crates)
}

fn compute(out: &mut Connection, crates: &[db_dump::Crate], limit: Option<usize>, measure: &Measure) -> Result<()> {
    let done = measured_versions(out)?;
    let todo: Vec<Todo> = crates
        .iter()
        .take(limit.unwrap_or(usize::MAX))
        .filter_map(|krate| {
            let latest = latest_unyanked(krate)?;
            Some(Todo {
                name: &krate.name,
                version: &latest.semver,
                downloads_per_month: downloads_per_month(krate),
                crate_size_bytes: latest.crate_size,
            })
        })
        .filter(|todo| {
            !done
                .get(todo.name)
                .is_some_and(|(version, report)| version == todo.version && report == criner_waste_report::VERSION)
        })
        .collect();
    log::info!("{} of {} crates to measure", todo.len(), crates.len());

    for batch in todo.chunks(BATCH) {
        let results: Vec<Result<Waste>> = std::thread::scope(|scope| {
            let threads: Vec<_> = batch
                .iter()
                .map(|todo| scope.spawn(|| measure(todo.name, todo.version)))
                .collect();
            threads
                .into_iter()
                .map(|thread| thread.join().expect("measuring does not panic"))
                .collect()
        });
        let transaction = out.transaction()?;
        for (todo, result) in batch.iter().zip(results) {
            match result {
                Ok(waste) => store(&transaction, todo, waste)?,
                // not stored, so the next run tries again
                Err(err) => log::warn!("{}-{}: {err}", todo.name, todo.version),
            }
        }
        transaction.commit()?;
    }
    Ok(())
}

fn download_and_measure(
    client: &reqwest::blocking::Client,
    bin_glob: &globset::GlobMatcher,
    name: &str,
    version: &str,
) -> Result<Waste> {
    let path = std::env::temp_dir().join(format!("criner-{name}-{version}-{}.crate", std::process::id()));
    let result = (|| {
        let url = format!("{CRATE_FILES_URL}/{name}/{name}-{version}.crate");
        client
            .get(url)
            .send()?
            .error_for_status()?
            .copy_to(&mut std::fs::File::create(&path)?)?;
        let mut progress = prodash::tree::Root::new().add_child("extract");
        let extracted = cpubound::exploded_crate_from_file(path.clone(), &mut progress, bin_glob)?;
        waste_of(name, version, extracted)
    })();
    if let Err(err) = std::fs::remove_file(&path)
        && err.kind() != std::io::ErrorKind::NotFound
    {
        log::warn!("could not remove {}: {err}", path.display());
    }
    result
}

fn waste_of(name: &str, version: &str, extracted: model::TaskResult) -> Result<Waste> {
    let model::TaskResult::ExplodedCrate {
        entries_meta_data,
        selected_entries,
    } = extracted
    else {
        return Err(Error::Bug("extracting a crate yields its exploded form"));
    };
    let package = TarPackage {
        entries_meta_data,
        entries: selected_entries,
    };
    match Report::from_package(name, version, package) {
        Report::Version {
            total_size_in_bytes,
            total_files,
            wasted_files,
            ..
        } => Ok(Waste {
            total_bytes: total_size_in_bytes,
            total_files,
            waste_bytes: wasted_files.iter().map(|(_, size)| size).sum(),
            wasted_files: wasted_files.len() as u64,
        }),
        _ => Err(Error::Bug("a package yields a version report")),
    }
}

/// The newest version that isn't yanked, a stable one if there is any.
fn latest_unyanked(krate: &db_dump::Crate) -> Option<&db_dump::CrateVersion> {
    let mut unyanked = krate.versions.iter().rev().filter(|v| !v.is_yanked);
    unyanked
        .clone()
        .find(|v| parse_semver(&v.semver).pre.is_empty())
        .or_else(|| unyanked.next())
}

/// Over all versions, as right after a release most downloads still go to the version before it.
fn downloads_per_month(krate: &db_dump::Crate) -> Option<u64> {
    krate
        .versions
        .iter()
        .map(|v| v.downloads_last_30_days.map(u64::from))
        .sum()
}

fn open(path: &Path) -> Result<Connection> {
    let connection = Connection::open(path)?;
    connection.execute_batch("PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;")?;
    init(&connection, path)?;
    Ok(connection)
}

fn init(connection: &Connection, path: &Path) -> Result<()> {
    let version: i64 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    if version != 0 && version != SCHEMA_VERSION {
        return Err(Error::Message(format!(
            "{} has schema version {version}, this criner expects {SCHEMA_VERSION}; delete the file yourself to rebuild it",
            path.display()
        )));
    }
    connection.execute_batch(
        "CREATE TABLE IF NOT EXISTS crate_waste (
            name                TEXT PRIMARY KEY NOT NULL,
            latest_version      TEXT NOT NULL,
            report_version      TEXT NOT NULL,
            downloads_per_month INTEGER,
            crate_size_bytes    INTEGER,
            total_bytes         INTEGER NOT NULL,
            total_files         INTEGER NOT NULL,
            waste_bytes         INTEGER NOT NULL,
            wasted_files        INTEGER NOT NULL
        ) WITHOUT ROWID;
        CREATE INDEX IF NOT EXISTS idx_waste ON crate_waste (waste_bytes DESC);",
    )?;
    connection.pragma_update(None, "user_version", SCHEMA_VERSION)?;
    Ok(())
}

/// Name to the latest version and report version a row was computed with.
fn measured_versions(connection: &Connection) -> Result<HashMap<String, (String, String)>> {
    let mut statement = connection.prepare("SELECT name, latest_version, report_version FROM crate_waste")?;
    let rows = statement.query_map([], |row| Ok((row.get(0)?, (row.get(1)?, row.get(2)?))))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn store(connection: &Connection, todo: &Todo, waste: Waste) -> Result<()> {
    connection.execute(
        "INSERT OR REPLACE INTO crate_waste
            (name, latest_version, report_version, downloads_per_month, crate_size_bytes,
             total_bytes, total_files, waste_bytes, wasted_files)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            todo.name,
            todo.version,
            criner_waste_report::VERSION,
            todo.downloads_per_month,
            todo.crate_size_bytes,
            waste.total_bytes,
            waste.total_files,
            waste.waste_bytes,
            waste.wasted_files,
        ],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;
    use std::sync::Mutex;
    use std::time::SystemTime;

    fn version(semver: &str, is_yanked: bool, downloads_last_30_days: Option<u32>) -> db_dump::CrateVersion {
        db_dump::CrateVersion {
            crate_size: Some(1000),
            created_at: SystemTime::UNIX_EPOCH,
            updated_at: SystemTime::UNIX_EPOCH,
            downloads: 0,
            features: Vec::new(),
            license: String::new(),
            semver: semver.into(),
            published_by: None,
            is_yanked,
            downloads_last_30_days,
            downloads_last_90_days: downloads_last_30_days,
        }
    }

    fn krate(name: &str, versions: Vec<db_dump::CrateVersion>) -> db_dump::Crate {
        db_dump::Crate {
            name: name.into(),
            stored_at: SystemTime::UNIX_EPOCH,
            created_at: SystemTime::UNIX_EPOCH,
            updated_at: SystemTime::UNIX_EPOCH,
            description: None,
            documentation: None,
            downloads: 0,
            homepage: None,
            readme: None,
            repository: None,
            versions,
            keywords: Vec::new(),
            categories: Vec::new(),
            created_by: None,
            owners: Vec::new(),
        }
    }

    fn waste(waste_bytes: u64) -> Waste {
        Waste {
            total_bytes: 100,
            total_files: 4,
            waste_bytes,
            wasted_files: 1,
        }
    }

    fn in_memory() -> Connection {
        let connection = Connection::open_in_memory().unwrap();
        init(&connection, Path::new(":memory:")).unwrap();
        connection
    }

    /// (name, latest_version, downloads_per_month, waste_bytes) of every row.
    fn rows(connection: &Connection) -> Vec<(String, String, Option<i64>, i64)> {
        connection
            .prepare("SELECT name, latest_version, downloads_per_month, waste_bytes FROM crate_waste ORDER BY name")
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap()
    }

    #[rstest]
    #[case::newest(&[("1.0.0", false), ("2.0.0", false)], Some("2.0.0"))]
    #[case::stable_over_newer_prerelease(&[("1.0.0", false), ("2.0.0-rc.1", false)], Some("1.0.0"))]
    #[case::skips_yanked(&[("1.0.0", false), ("2.0.0", true)], Some("1.0.0"))]
    #[case::prerelease_if_nothing_else(&[("1.0.0-alpha", false)], Some("1.0.0-alpha"))]
    #[case::all_yanked(&[("1.0.0", true)], None)]
    #[case::no_versions(&[], None)]
    fn the_latest_version_is_the_newest_stable_one_that_is_not_yanked(
        #[case] versions: &[(&str, bool)],
        #[case] expected: Option<&str>,
    ) {
        let krate = krate(
            "x",
            versions
                .iter()
                .map(|(semver, yanked)| version(semver, *yanked, None))
                .collect(),
        );
        assert_eq!(latest_unyanked(&krate).map(|v| v.semver.as_str()), expected);
    }

    #[rstest]
    #[case::summed_over_versions(&[Some(10), Some(5)], Some(15))]
    #[case::unknown_if_any_is(&[Some(10), None], None)]
    fn downloads_are_summed_over_all_versions(#[case] per_version: &[Option<u32>], #[case] expected: Option<u64>) {
        let versions = per_version.iter().map(|d| version("1.0.0", false, *d)).collect();
        assert_eq!(downloads_per_month(&krate("x", versions)), expected);
    }

    #[rstest]
    #[case::new(0, true)]
    #[case::current(SCHEMA_VERSION, true)]
    #[case::other(SCHEMA_VERSION + 1, false)]
    fn only_a_database_of_this_schema_version_is_used(#[case] stored: i64, #[case] usable: bool) {
        let connection = Connection::open_in_memory().unwrap();
        connection.pragma_update(None, "user_version", stored).unwrap();
        assert_eq!(init(&connection, Path::new(":memory:")).is_ok(), usable);
    }

    #[test]
    fn the_latest_version_of_each_crate_is_measured_and_stored() {
        let mut out = in_memory();
        let crates = [
            krate(
                "a",
                vec![version("1.0.0", false, Some(10)), version("1.1.0", false, Some(5))],
            ),
            krate("gone", vec![version("1.0.0", true, Some(1))]),
        ];
        let measured = Mutex::new(Vec::new());
        compute(&mut out, &crates, None, &|name, version| {
            measured.lock().unwrap().push(format!("{name}-{version}"));
            Ok(waste(40))
        })
        .unwrap();

        assert_eq!(*measured.lock().unwrap(), ["a-1.1.0"]);
        assert_eq!(rows(&out), [("a".into(), "1.1.0".into(), Some(15), 40)]);
    }

    #[test]
    fn a_resumed_run_only_measures_what_changed() {
        let mut out = in_memory();
        let calls = std::sync::atomic::AtomicUsize::new(0);
        let measure = |_: &str, _: &str| {
            calls.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            Ok(waste(40))
        };
        let mut crates = vec![krate("a", vec![version("1.0.0", false, Some(1))])];

        compute(&mut out, &crates, None, &measure).unwrap();
        compute(&mut out, &crates, None, &measure).unwrap();
        assert_eq!(
            calls.load(std::sync::atomic::Ordering::Relaxed),
            1,
            "nothing new on the second run"
        );

        crates[0].versions.push(version("2.0.0", false, Some(1)));
        compute(&mut out, &crates, None, &measure).unwrap();
        assert_eq!(calls.load(std::sync::atomic::Ordering::Relaxed), 2);
        assert_eq!(rows(&out)[0].1, "2.0.0");
    }

    #[test]
    fn a_failed_measurement_stores_nothing_and_is_retried() {
        let mut out = in_memory();
        let crates = [krate("a", vec![version("1.0.0", false, Some(1))])];

        compute(&mut out, &crates, None, &|_, _| Err(Error::Bug("download failed"))).unwrap();
        assert!(rows(&out).is_empty());

        compute(&mut out, &crates, None, &|_, _| Ok(waste(40))).unwrap();
        assert_eq!(rows(&out).len(), 1);
    }

    #[test]
    fn the_limit_keeps_the_first_crates() {
        let mut out = in_memory();
        let crates = ["a", "b", "c"].map(|name| krate(name, vec![version("1.0.0", false, Some(1))]));

        compute(&mut out, &crates, Some(2), &|_, _| Ok(waste(40))).unwrap();
        assert_eq!(rows(&out).iter().map(|r| r.0.as_str()).collect::<Vec<_>>(), ["a", "b"]);
    }
}
