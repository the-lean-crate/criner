use crate::Result;
use std::path::{Path, PathBuf};

mod serde;
mod table;
pub use table::*;

#[derive(Clone)]
pub struct Db {
    sqlite_path: PathBuf,
}

impl Db {
    pub fn open(path: impl AsRef<Path>) -> Result<Db> {
        std::fs::create_dir_all(&path)?;
        let sqlite_path = path.as_ref().join("db.msgpack.sqlite");
        {
            let connection = rusqlite::Connection::open(&sqlite_path)?;
            connection.execute_batch("
                PRAGMA journal_mode = WAL;          -- better write-concurrency
                PRAGMA synchronous = NORMAL;        -- fsync only in critical moments
                PRAGMA wal_autocheckpoint = 1000;   -- write WAL changes back every 1000 pages, for an in average 1MB WAL file. May affect readers if number is increased
                PRAGMA wal_checkpoint(TRUNCATE);    -- free some space by truncating possibly massive WAL files from the last run.
                CREATE TABLE IF NOT EXISTS 'crates.io-crate' (
                    key             TEXT PRIMARY KEY NOT NULL,
                    data            BLOB NOT NULL
                );
            ")?;
        }

        Ok(Db { sqlite_path })
    }

    pub fn open_connection(&self) -> Result<ThreadSafeConnection> {
        Ok(std::sync::Arc::new(parking_lot::Mutex::new(
            rusqlite::Connection::open(&self.sqlite_path)?,
        )))
    }

    pub fn open_connection_no_async_with_busy_wait(&self) -> Result<rusqlite::Connection> {
        let mut connection = rusqlite::Connection::open(&self.sqlite_path)?;
        connection.busy_handler(Some(sleeper))?;
        Ok(connection)
    }
}

fn sleeper(attempts: i32) -> bool {
    tracing::warn!("SQLITE_BUSY, retrying after 50ms (attempt {})", attempts);
    std::thread::sleep(std::time::Duration::from_millis(50));
    true
}
