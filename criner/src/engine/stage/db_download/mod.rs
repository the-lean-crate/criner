use crate::model::db_dump;
use crate::{
    Error, Result, engine::work, persistence::Db, persistence::TableAccess, persistence::new_key_value_insertion,
};
use bytesize::ByteSize;
use futures_util::FutureExt;
use rusqlite::TransactionBehavior;
use rusqlite::params;
use std::{fs::File, io::BufReader, path::PathBuf};

mod convert;
mod csv_model;
mod downloads;
mod from_csv;
mod tables;
use tables::{Dump, Table, Tables};

fn store(db: Db, crates: Vec<db_dump::Crate>, mut progress: prodash::tree::Item) -> Result<()> {
    let now = std::time::SystemTime::now();
    let crates_len = crates.len();
    progress.init(Some(crates_len), Some("crates stored".into()));
    let mut connection = db.open_connection_no_async_with_busy_wait()?;
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    {
        let mut insert = new_key_value_insertion("crates.io-crate", &transaction)?;
        for mut krate in crates.into_iter() {
            progress.inc();
            krate.stored_at = now;
            let data = rmp_serde::to_vec(&krate)?;
            insert.execute(params![krate.name, data])?;
        }
    }
    transaction.commit()?;
    progress.done(format!("Stored {} crates in database", crates_len));
    Ok(())
}

pub(crate) fn extract_and_ingest(db: Db, progress: prodash::tree::Item, db_file_path: PathBuf) -> Result<()> {
    let archive = flate2::read::GzDecoder::new(BufReader::new(File::open(&db_file_path)?));
    let mut progress = progress;
    let crates = read_dump(archive, &mut progress)?;
    progress.set_name("storing crates");
    progress.set(4);
    store(db, crates, progress.add_child("persist"))
}

/// Reads the tar archive of a db-dump into the crates it describes.
fn read_dump(archive: impl std::io::Read, progress: &mut prodash::tree::Item) -> Result<Vec<db_dump::Crate>> {
    progress.init(None, Some("csv files".into()));
    let mut archive = tar::Archive::new(archive);
    let mut num_files_seen = 0;
    let mut num_bytes_seen = 0;
    let mut tables = Tables::default();

    for (eid, entry) in archive.entries()?.enumerate() {
        num_files_seen = eid + 1;
        progress.set(eid);

        let entry = entry?;
        let entry_size = entry.header().size()?;
        num_bytes_seen += entry_size;

        let path = entry.path()?.into_owned();
        if let Some(table) = Table::from_path(&path) {
            let done_msg = format!("extracted '{}' with size {}", path.display(), ByteSize(entry_size));
            tables.read(table, entry, progress)?;
            progress.done(done_msg);
        }
    }
    progress.done(format!(
        "Saw {} files and a total of {}",
        num_files_seen,
        ByteSize(num_bytes_seen)
    ));

    let Dump {
        teams,
        categories,
        versions,
        keywords,
        users,
        crates,
        crate_owners,
        crates_categories,
        crates_keywords,
        crate_downloads,
        version_downloads,
    } = tables.complete()?;

    progress.init(Some(4), Some("conversion steps".into()));
    progress.set_name("transform actors");
    progress.set(1);
    let actors_by_id = convert::into_actors_by_id(users, teams, progress.add_child("actors"));

    progress.set_name("transform versions");
    progress.set(2);
    let versions_by_crate_id = convert::into_versions_by_crate_id(
        versions,
        &actors_by_id,
        &version_downloads,
        progress.add_child("versions"),
    );

    progress.set_name("transform crates");
    progress.set(3);
    let crates = convert::into_crates(
        crates,
        keywords,
        crates_keywords,
        categories,
        crates_categories,
        actors_by_id,
        crate_owners,
        versions_by_crate_id,
        crate_downloads,
        progress.add_child("crates"),
    );

    Ok(crates)
}

fn cleanup(db_file_path: PathBuf, mut progress: prodash::tree::Item) -> Result<()> {
    let glob_pattern = db_file_path
        .parent()
        .expect("parent directory for db dump")
        .join("[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]-*")
        .with_extension(db_file_path.extension().expect("file extension"));
    let pattern = glob::Pattern::new(glob_pattern.to_str().expect("db dump path is valid utf8 string"))?;
    if !pattern.matches_path(&db_file_path) {
        return Err(crate::Error::Message(format!(
            "BUG: Pattern {} did not match the original database path '{}'",
            pattern,
            db_file_path.display()
        )));
    }

    for file in glob::glob(pattern.as_str())? {
        let file = file?;
        if file != db_file_path {
            std::fs::remove_file(&file)?;
            progress.done(format!("Deleted old db-dump at '{}'", file.display()));
        }
    }
    Ok(())
}

pub async fn schedule(
    db: Db,
    assets_dir: PathBuf,
    mut progress: prodash::tree::Item,
    startup_time: std::time::SystemTime,
) -> Result<()> {
    let (tx_result, rx_result) = async_channel::bounded(1);
    let tx_io = {
        let (tx_io, rx) = async_channel::bounded(1);
        let max_retries_on_timeout = 80;
        crate::spawn(
            work::generic::processor(
                db.clone(),
                progress.add_child("↓ IDLE"),
                rx,
                work::iobound::Agent::new(&db, tx_result, {
                    move |_, _, output_file_path| Some(output_file_path.to_path_buf())
                })?,
                max_retries_on_timeout,
            )
            .map(|r| {
                if let Err(e) = r {
                    log::warn!("db download: iobound processor failed: {}", e);
                }
            }),
        )
        .detach();
        tx_io
    };

    let today_yyyy_mm_dd = time::OffsetDateTime::now_local()
        .unwrap_or_else(|_| time::OffsetDateTime::now_utc())
        .format(&time::macros::format_description!("[year]-[month]-[day]"))
        .expect("formattable");
    let file_suffix = "db-dump.tar.gz";
    let task_key = format!(
        "{}{}{}",
        "crates-io-db-dump",
        crate::persistence::KEY_SEP_CHAR,
        today_yyyy_mm_dd
    );

    let db_file_path = assets_dir
        .join("crates-io-db")
        .join(format!("{}-{}", today_yyyy_mm_dd, file_suffix));
    let tasks = db.open_tasks()?;
    if tasks
        .get(&task_key)?
        .map(|t| t.can_be_started(startup_time) || t.state.is_complete()) // always allow the extractor to run - must be idempotent
        .unwrap_or(true)
    {
        tx_io
            .send(work::iobound::DownloadRequest {
                output_file_path: db_file_path.clone(),
                progress_name: "db dump".to_string(),
                task_key,
                crate_name_and_version: None,
                kind: "tar.gz",
                url: "https://static.crates.io/db-dump.tar.gz".to_string(),
            })
            .await
            .map_err(Error::send_msg("Download Request"))?;
        drop(tx_io);
        if let Ok(db_file_path) = rx_result.recv().await {
            blocking::unblock({
                let progress = progress.add_child("ingest");
                move || extract_and_ingest(db, progress, db_file_path)
            })
            .await
            .map_err(|err| {
                progress.fail(format!("ingestion failed: {}", err));
                err
            })?;
        }
    }

    blocking::unblock(move || cleanup(db_file_path, progress.add_child("removing old db-dumps"))).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, SystemTime};

    macro_rules! fixtures {
        ($($table:literal),*) => {
            [$(($table, include_str!(concat!("dump_test/", $table, ".csv")))),*]
        };
    }

    /// `1.0.0` has download rows 1, 29 and 60 days before the dump, `2.0.0` has none.
    const DUMP: [(&str, &str); 11] = fixtures!(
        "keywords",
        "categories",
        "teams",
        "users",
        "crates",
        "versions",
        "crate_owners",
        "crates_categories",
        "crates_keywords",
        "crate_downloads",
        "version_downloads"
    );

    fn read(files: &[(&str, &str)]) -> Result<Vec<db_dump::Crate>> {
        let mut archive = tar::Builder::new(Vec::new());
        for (table, content) in files {
            let mut header = tar::Header::new_gnu();
            header.set_size(content.len() as u64);
            header.set_mode(0o644);
            archive.append_data(
                &mut header,
                format!("2026-12-10-020017/data/{table}.csv"),
                content.as_bytes(),
            )?;
        }
        read_dump(
            archive.into_inner()?.as_slice(),
            &mut prodash::tree::Root::new().add_child("test"),
        )
    }

    #[test]
    fn a_dump_is_read_with_recent_download_counts_per_version() -> Result<()> {
        let crates = read(&DUMP)?;

        let [krate] = crates.as_slice() else {
            panic!("one crate expected, got {}", crates.len())
        };
        assert_eq!(
            krate.created_at,
            SystemTime::UNIX_EPOCH + Duration::new(1445428094, 991_765_000)
        );
        let downloads = |semver: &str| {
            let v = krate.versions.iter().find(|v| v.semver == semver).unwrap();
            (v.downloads_last_30_days, v.downloads_last_90_days)
        };
        assert_eq!(downloads("1.0.0"), (Some(30), Some(60)));
        assert_eq!(downloads("2.0.0"), (Some(0), Some(0)));
        Ok(())
    }

    #[test]
    fn a_dump_missing_a_table_names_it() {
        let files: Vec<_> = DUMP.into_iter().filter(|(name, _)| *name != "keywords").collect();
        let err = read(&files).expect_err("keywords.csv is required");
        assert_eq!(err.to_string(), "expected keywords.csv in crates-io db dump");
    }
}
