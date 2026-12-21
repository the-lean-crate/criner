//! The sqlite file the measurements go into.

use super::plan::{Pending, downloads_per_month};
use super::waste::Waste;
use crate::{Error, Result};
use rusqlite::{Connection, named_params};
use rusqlite_migration::{M, Migrations};
use std::collections::HashMap;
use std::path::Path;

const MIGRATION_FILES: &[M] = &[
    M::up(include_str!("migrations/0001_crate_waste.sql")),
    M::up(include_str!("migrations/0002_crate_file_missing.sql")),
];
pub(super) const MIGRATIONS: Migrations = Migrations::from_slice(MIGRATION_FILES);

/// The sqlite file the measurements go into.
pub(super) struct Store(Connection);

impl Store {
    pub(super) fn open(path: &Path) -> Result<Self> {
        let mut connection = Connection::open(path)?;
        connection.execute_batch("PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;")?;
        MIGRATIONS.to_latest(&mut connection).map_err(|source| Error::Migrate {
            path: path.to_owned(),
            source,
        })?;
        Ok(Self(connection))
    }

    /// Name to the latest version of it that is done: measured by the current report logic, or without a crate file.
    pub(super) fn measured_versions(&self) -> Result<HashMap<String, String>> {
        let mut versions = self.versions(
            "SELECT name, latest_version FROM crate_waste WHERE report_version = :report_version",
            named_params! {":report_version": criner_waste_report::VERSION},
        )?;
        // after, as a version without a file is newer than the one measured
        versions.extend(self.versions("SELECT name, version FROM crate_file_missing", [])?);
        Ok(versions)
    }

    fn versions(&self, query: &str, params: impl rusqlite::Params) -> Result<HashMap<String, String>> {
        let mut statement = self.0.prepare(query)?;
        let rows = statement.query_map(params, |row| Ok((row.get(0)?, row.get(1)?)))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub(super) fn save_missing(&self, pending: &Pending) -> Result<()> {
        self.0.execute(
            "INSERT OR REPLACE INTO crate_file_missing (name, version) VALUES (:name, :version)",
            named_params! {":name": pending.krate.name, ":version": pending.latest.semver},
        )?;
        Ok(())
    }

    pub(super) fn save(&self, pending: &Pending, waste: Waste) -> Result<()> {
        self.0.execute(
            "DELETE FROM crate_file_missing WHERE name = :name",
            named_params! {":name": pending.krate.name},
        )?;
        self.0.execute(
            "INSERT OR REPLACE INTO crate_waste
                (name, latest_version, report_version, downloads_per_month, crate_size_bytes,
                 total_bytes, total_files, waste_bytes, wasted_files)
             VALUES (:name, :latest_version, :report_version, :downloads_per_month, :crate_size_bytes,
                 :total_bytes, :total_files, :waste_bytes, :wasted_files)",
            named_params! {
                ":name": pending.krate.name,
                ":latest_version": pending.latest.semver,
                ":report_version": criner_waste_report::VERSION,
                ":downloads_per_month": downloads_per_month(pending.krate),
                ":crate_size_bytes": pending.latest.crate_size,
                ":total_bytes": waste.total_bytes,
                ":total_files": waste.total_files,
                ":waste_bytes": waste.waste_bytes,
                ":wasted_files": waste.wasted_files,
            },
        )?;
        Ok(())
    }
}

/// What the tests of the other modules read the store with.
#[cfg(test)]
pub(super) mod testing {
    use super::*;

    impl Store {
        pub(in crate::waste_db) fn in_memory() -> Self {
            let mut connection = Connection::open_in_memory().unwrap();
            MIGRATIONS.to_latest(&mut connection).unwrap();
            Self(connection)
        }

        pub(in crate::waste_db) fn rows(&self) -> Vec<Row> {
            self.0
                .prepare("SELECT name, latest_version, downloads_per_month, waste_bytes FROM crate_waste ORDER BY name")
                .unwrap()
                .query_map([], |r| {
                    Ok(Row {
                        name: r.get(0)?,
                        latest_version: r.get(1)?,
                        downloads_per_month: r.get(2)?,
                        waste_bytes: r.get(3)?,
                    })
                })
                .unwrap()
                .collect::<rusqlite::Result<_>>()
                .unwrap()
        }
    }

    #[derive(Debug, PartialEq, Eq)]
    pub(in crate::waste_db) struct Row {
        pub(in crate::waste_db) name: String,
        pub(in crate::waste_db) latest_version: String,
        pub(in crate::waste_db) downloads_per_month: Option<i64>,
        pub(in crate::waste_db) waste_bytes: i64,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_migrations_apply() {
        MIGRATIONS.validate().unwrap();
    }
}
