//! The crates of a crates.io db-dump, ingested into the criner db.

use crate::Result;
use crate::engine::stage::db_download;
use crate::model::db_dump;
use crate::persistence::{Db, key_value_iter, new_key_value_query_old_to_new};
use std::path::{Path, PathBuf};

/// Every crate in the db at `db_path`, most downloaded first, after ingesting `ingest` into it if given.
pub(super) fn crates_by_downloads(db_path: &Path, ingest: Option<PathBuf>) -> Result<Vec<db_dump::Crate>> {
    let db = Db::open(db_path)?;
    if let Some(dump) = ingest {
        tracing::info!("ingesting {}", dump.display());
        let progress = prodash::tree::Root::new().add_child("db-dump ingest");
        db_download::extract_and_ingest(db.clone(), progress, dump)?;
    }
    let connection = db.open_connection()?;
    let connection = connection.lock();
    let mut statement = new_key_value_query_old_to_new("'crates.io-crate'", &connection)?;
    let mut crates = key_value_iter::<db_dump::Crate>(&mut statement)?
        .map(|entry| entry.map(|(_name, krate)| krate))
        .collect::<Result<Vec<_>>>()?;
    crates.sort_by_key(|krate| std::cmp::Reverse(krate.downloads));
    tracing::info!("read {} crates from {}", crates.len(), db_path.display());
    Ok(crates)
}
