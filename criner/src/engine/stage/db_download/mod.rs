use crate::model::db_dump;
use crate::{Result, persistence::Db, persistence::new_key_value_insertion};
use bytesize::ByteSize;
use rusqlite::TransactionBehavior;
use rusqlite::params;

mod convert;
mod csv_model;
mod downloads;
mod from_csv;
mod tables;
use tables::{Dump, Table, Tables};

fn store(db: Db, crates: Vec<db_dump::Crate>) -> Result<()> {
    let crates_len = crates.len();
    tracing::info!("storing {crates_len} crates");
    let mut connection = db.open_connection_no_async_with_busy_wait()?;
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    // the table mirrors the dump, so crates that are gone from it are gone from here
    transaction.execute("DELETE FROM 'crates.io-crate'", [])?;
    {
        let mut insert = new_key_value_insertion("crates.io-crate", &transaction)?;
        for krate in crates {
            let data = rmp_serde::to_vec(&krate)?;
            insert.execute(params![krate.name, data])?;
        }
    }
    transaction.commit()?;
    Ok(())
}

pub(crate) fn extract_and_ingest(db: Db, tarball: impl std::io::Read) -> Result<()> {
    let crates = read_dump(flate2::read::GzDecoder::new(tarball))?;
    store(db, crates)
}

/// Reads the tar archive of a db-dump into the crates it describes.
fn read_dump(archive: impl std::io::Read) -> Result<Vec<db_dump::Crate>> {
    let mut archive = tar::Archive::new(archive);
    let mut num_files_seen = 0;
    let mut num_bytes_seen = 0;
    let mut tables = Tables::default();

    for (eid, entry) in archive.entries()?.enumerate() {
        num_files_seen = eid + 1;

        let entry = entry?;
        let entry_size = entry.header().size()?;
        num_bytes_seen += entry_size;

        let path = entry.path()?.into_owned();
        if let Some(table) = Table::from_path(&path) {
            let done_msg = format!("extracted '{}' with size {}", path.display(), ByteSize(entry_size));
            tables.read(table, entry)?;
            tracing::info!("{done_msg}");
        }
    }
    tracing::info!("saw {num_files_seen} files and a total of {}", ByteSize(num_bytes_seen));

    let Dump {
        versions,
        crates,
        crate_downloads,
        version_downloads,
    } = tables.complete()?;

    tracing::info!("transforming versions and crates");
    let versions_by_crate_id = convert::into_versions_by_crate_id(versions, &version_downloads);
    let crates = convert::into_crates(crates, versions_by_crate_id, crate_downloads)?;

    Ok(crates)
}

#[cfg(test)]
mod tests {
    use super::*;

    macro_rules! fixtures {
        ($($table:literal),*) => {
            [$(($table, include_str!(concat!("dump_test/", $table, ".csv")))),*]
        };
    }

    /// `1.0.0` has download rows 1, 29 and 60 days before the dump, `2.0.0` has none.
    const DUMP: [(&str, &str); 4] = fixtures!("crates", "versions", "crate_downloads", "version_downloads");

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
        read_dump(archive.into_inner()?.as_slice())
    }

    #[test]
    fn a_dump_is_read_with_recent_download_counts_per_version() -> Result<()> {
        let crates = read(&DUMP)?;

        let [krate] = crates.as_slice() else {
            panic!("one crate expected, got {}", crates.len())
        };
        let downloads = |semver: &str| {
            krate
                .versions
                .iter()
                .find(|v| v.semver == semver)
                .unwrap()
                .downloads_last_30_days
        };
        assert_eq!(downloads("1.0.0"), Some(30));
        assert_eq!(downloads("2.0.0"), Some(0));
        Ok(())
    }

    #[test]
    fn a_dump_missing_a_table_names_it() {
        let files: Vec<_> = DUMP.into_iter().filter(|(name, _)| *name != "versions").collect();
        let err = read(&files).expect_err("versions.csv is required");
        assert_eq!(err.to_string(), "expected versions.csv in crates-io db dump");
    }
}
