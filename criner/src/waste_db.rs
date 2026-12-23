//! `waste-db`: package waste of each crate's latest version, one sqlite row per crate.
//! Each row commits as it is measured and up-to-date crates are skipped, so an interrupted run resumes.

mod dump;
#[cfg(test)]
mod fixtures;
mod plan;
mod store;
mod waste;

use crate::Result;
use crate::crates_io::{Client, Config};
pub use crate::crates_io::{DB_DUMP_URL, Url};
use crate::model::db_dump;
use futures_util::{StreamExt, stream};
use plan::{Plan, plan};
use std::path::{Path, PathBuf};
use std::time::Duration;
use store::Store;
use tracing::Instrument;
use waste::{Waste, waste_of_crate_file};

/// Crates downloaded at the same time.
const CONCURRENCY: usize = 8;

/// Crates between two progress lines.
const PROGRESS_EVERY: usize = 1000;

/// How much of the rate of the latest interval goes into the one that is shown.
const SMOOTHING: f64 = 0.2;

pub struct Options {
    /// The database the db-dump is ingested into and read from.
    pub db_path: PathBuf,
    /// The sqlite file to create or update in place.
    pub output: PathBuf,
    /// Ingest this tarball instead of downloading one.
    pub db_dump: Option<PathBuf>,
    /// Where to download the db-dump.
    pub db_dump_url: Url,
    /// Only the most downloaded crates.
    pub limit: Option<usize>,
    /// Stop measuring after this long.
    pub time_limit: Option<Duration>,
    /// For the User-Agent, per https://crates.io/data-access
    pub contact: String,
}

pub fn run(options: Options) -> Result<()> {
    let client = Client::new(&options.contact, Config::default())?;
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?
        .block_on(async {
            let tarball = tarball(&client, options.db_dump.as_deref(), &options.db_dump_url).await?;
            let crates = dump::crates_by_downloads(&options.db_path, tarball.as_slice())?;
            let deadline = options.time_limit.map(|limit| tokio::time::Instant::now() + limit);
            compute(
                &Store::open(&options.output)?,
                &crates,
                options.limit,
                deadline,
                &client,
            )
            .await
        })
}

/// The tarball at `path`, else downloaded from `url`.
async fn tarball(client: &Client, path: Option<&Path>, url: &Url) -> Result<Vec<u8>> {
    match path {
        Some(path) => Ok(std::fs::read(path)?),
        None => {
            let mut tarball = Vec::new();
            client.db_dump(url, &mut tarball).await?;
            Ok(tarball)
        }
    }
}

async fn compute(
    store: &Store,
    crates: &[db_dump::Crate],
    limit: Option<usize>,
    deadline: Option<tokio::time::Instant>,
    client: &Client,
) -> Result<()> {
    let Plan { pending, current } = plan(crates, limit, &store.measured_versions()?)?;
    tracing::info!(
        "{} crates to measure, {current} already measured at their latest version, of {} in the db-dump",
        pending.len(),
        crates.len()
    );

    let mut measured = stream::iter(&pending)
        .map(|p| {
            let span = tracing::info_span!("crate", name = %p.krate.name, version = %p.latest.semver);
            async move {
                tracing::debug!("measuring");
                let result = measure(client, &p.krate.name, &p.latest.semver).await;
                match &result {
                    Ok(Measured::Waste(waste)) => tracing::debug!(waste.waste_bytes, waste.total_bytes, "measured"),
                    Ok(Measured::NoCrateFile) => tracing::warn!("crates.io has no crate file"),
                    // not stored, so the next run tries again
                    Err(err) => tracing::warn!("{err}"),
                }
                (p, result)
            }
            .instrument(span)
        })
        .buffer_unordered(CONCURRENCY);
    let mut interval_started = std::time::Instant::now();
    let mut per_second: Option<f64> = None;
    let (mut failed, mut no_crate_file, mut done) = (0, 0, 0);
    while let Some((p, result)) = next_before(&mut measured, deadline).await {
        match result {
            Ok(Measured::Waste(waste)) => store.save(p, waste)?,
            Ok(Measured::NoCrateFile) => {
                no_crate_file += 1;
                store.save_missing(p)?
            }
            Err(_) => failed += 1,
        }
        done += 1;
        if done % PROGRESS_EVERY == 0 {
            let latest = PROGRESS_EVERY as f64 / interval_started.elapsed().as_secs_f64();
            interval_started = std::time::Instant::now();
            // a moving average, as crates get smaller the further down the downloads they are
            let per_second = *per_second.insert(per_second.map_or(latest, |avg| avg + (latest - avg) * SMOOTHING));
            let remaining = jiff::SignedDuration::from_secs(((pending.len() - done) as f64 / per_second) as i64);
            tracing::info!(
                "{done} of {} crates done, {no_crate_file} without a crate file, {failed} failed, {per_second:.0} a second, about {remaining:#} left",
                pending.len(),
            );
        }
    }
    if done < pending.len() {
        tracing::info!(
            "time limit reached, {} crates are left for the next run",
            pending.len() - done
        );
    }
    tracing::info!(
        "measured {}, {no_crate_file} without a crate file, {failed} failed",
        done - failed - no_crate_file
    );
    Ok(())
}

/// The next item, `None` at the end or past the deadline.
async fn next_before<S: futures_util::Stream + Unpin>(
    stream: &mut S,
    deadline: Option<tokio::time::Instant>,
) -> Option<S::Item> {
    match deadline {
        Some(deadline) => tokio::time::timeout_at(deadline, stream.next()).await.ok().flatten(),
        None => stream.next().await,
    }
}

enum Measured {
    Waste(Waste),
    /// crates.io does not serve the file, and will not later.
    NoCrateFile,
}

async fn measure(client: &Client, name: &str, version: &str) -> Result<Measured> {
    let Some(crate_file) = client.crate_file(name, version).await? else {
        return Ok(Measured::NoCrateFile);
    };
    let (name, version) = (name.to_owned(), version.to_owned());
    // so what the cpu work logs is about this crate
    let span = tracing::Span::current();
    // cpu work, which would hold up the downloads running on this thread
    tokio::task::spawn_blocking(move || span.in_scope(|| waste_of_crate_file(&name, &version, crate_file)))
        .await?
        .map(Measured::Waste)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::waste_db::fixtures::{krate, package, version};
    use crate::waste_db::store::testing::Row;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    async fn mock_client() -> (MockServer, Client) {
        let server = MockServer::start().await;
        let millisecond = std::time::Duration::from_millis(1);
        let config = Config {
            base_url: server.uri().parse().unwrap(),
            chunk_read_timeout: millisecond * 50,
            retry_delay: millisecond..=millisecond,
            ..Config::default()
        };
        let client = Client::new("criner-test", config).unwrap();
        (server, client)
    }

    /// Serves `package()` for this crate version, and expects it to be downloaded `times` times.
    async fn serve(server: &MockServer, name: &str, version: &str, times: u64) {
        Mock::given(method("GET"))
            .and(path(format!("/crates/{name}/{name}-{version}.crate")))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(package()))
            .expect(times)
            .mount(server)
            .await;
    }

    #[tokio::test]
    async fn without_a_file_the_db_dump_is_downloaded_from_the_url() {
        let (server, client) = mock_client().await;
        Mock::given(method("GET"))
            .and(path("/dump.tar.gz"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes("the dump"))
            .expect(1)
            .mount(&server)
            .await;
        let url = format!("{}/dump.tar.gz", server.uri()).parse().unwrap();

        assert_eq!(tarball(&client, None, &url).await.unwrap(), b"the dump");
    }

    #[tokio::test]
    async fn the_latest_version_of_each_crate_is_downloaded_measured_and_stored() {
        let (server, client) = mock_client().await;
        serve(&server, "a", "1.1.0", 1).await;
        serve(&server, "unknown", "1.0.0", 1).await;
        let out = Store::in_memory();
        let crates = [
            krate(
                "a",
                vec![version("1.0.0", false, Some(10)), version("1.1.0", false, Some(5))],
            ),
            krate("gone", vec![version("1.0.0", true, Some(1))]),
            krate("unknown", vec![version("1.0.0", false, None)]),
        ];

        compute(&out, &crates, None, None, &client).await.unwrap();

        assert_eq!(
            out.rows(),
            [
                Row {
                    name: "a".into(),
                    latest_version: "1.1.0".into(),
                    downloads_per_month: Some(15),
                    waste_bytes: 23
                },
                Row {
                    name: "unknown".into(),
                    latest_version: "1.0.0".into(),
                    downloads_per_month: None,
                    waste_bytes: 23
                },
            ],
            "downloads are summed over versions, and unknown if any is"
        );
    }

    #[tokio::test]
    async fn a_resumed_run_only_downloads_what_changed() {
        let (server, client) = mock_client().await;
        serve(&server, "a", "1.0.0", 1).await;
        serve(&server, "a", "2.0.0", 1).await;
        let out = Store::in_memory();
        let mut crates = vec![krate("a", vec![version("1.0.0", false, Some(1))])];

        compute(&out, &crates, None, None, &client).await.unwrap();
        compute(&out, &crates, None, None, &client).await.unwrap();
        crates[0].versions.push(version("2.0.0", false, Some(1)));
        compute(&out, &crates, None, None, &client).await.unwrap();

        assert_eq!(out.rows()[0].latest_version, "2.0.0");
    }

    #[tokio::test]
    async fn a_download_that_keeps_failing_stores_nothing_and_is_tried_again_next_run() {
        let (server, client) = mock_client().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(500))
            .mount(&server)
            .await;
        let out = Store::in_memory();
        let crates = [krate("a", vec![version("1.0.0", false, Some(1))])];

        compute(&out, &crates, None, None, &client).await.unwrap();
        assert!(out.rows().is_empty());

        server.reset().await;
        serve(&server, "a", "1.0.0", 1).await;
        compute(&out, &crates, None, None, &client).await.unwrap();
        assert_eq!(out.rows().len(), 1);
    }

    #[tokio::test]
    async fn a_crate_file_crates_io_does_not_have_is_recorded_and_not_asked_for_again() {
        let (server, client) = mock_client().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(404))
            .expect(1)
            .mount(&server)
            .await;
        let out = Store::in_memory();
        let crates = [krate("a", vec![version("1.0.0", false, Some(1))])];

        compute(&out, &crates, None, None, &client).await.unwrap();
        compute(&out, &crates, None, None, &client).await.unwrap();

        assert!(out.rows().is_empty());
    }

    #[tokio::test]
    async fn a_run_past_its_deadline_stores_nothing_and_the_next_run_measures_the_crate() {
        let (server, client) = mock_client().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(package()))
            .mount(&server)
            .await;
        let out = Store::in_memory();
        let crates = [krate("a", vec![version("1.0.0", false, Some(1))])];

        let passed = tokio::time::Instant::now() - Duration::from_secs(1);
        compute(&out, &crates, None, Some(passed), &client).await.unwrap();
        assert!(out.rows().is_empty());

        compute(&out, &crates, None, None, &client).await.unwrap();
        assert_eq!(out.rows().len(), 1);
    }
}
