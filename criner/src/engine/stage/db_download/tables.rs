//! The csv tables of the crates.io db-dump that we read, and the typed contents of each.

use super::{csv_model, downloads, from_csv};
use crate::{Error, Result};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug)]
pub enum Table {
    Versions,
    Crates,
    CrateDownloads,
    VersionDownloads,
}

impl Table {
    const ALL: [Table; 4] = [
        Table::Versions,
        Table::Crates,
        Table::CrateDownloads,
        Table::VersionDownloads,
    ];

    fn name(self) -> &'static str {
        match self {
            Table::Versions => "versions",
            Table::Crates => "crates",
            Table::CrateDownloads => "crate_downloads",
            Table::VersionDownloads => "version_downloads",
        }
    }

    pub fn from_path(path: &std::path::Path) -> Option<Table> {
        let stem = path.file_name()?.to_str()?.strip_suffix(".csv")?;
        Table::ALL.into_iter().find(|table| table.name() == stem)
    }
}

#[derive(Default)]
pub struct Tables {
    versions: Option<Vec<csv_model::Version>>,
    crates: Option<Vec<csv_model::Crate>>,
    crate_downloads: Option<BTreeMap<csv_model::Id, u64>>,
    version_downloads: Option<downloads::ByVersionId>,
}

pub struct Dump {
    pub versions: Vec<csv_model::Version>,
    pub crates: Vec<csv_model::Crate>,
    pub crate_downloads: BTreeMap<csv_model::Id, u64>,
    pub version_downloads: downloads::ByVersionId,
}

impl Tables {
    pub fn read(&mut self, table: Table, entry: tar::Entry<'_, impl std::io::Read>) -> Result<()> {
        match table {
            Table::Versions => self.versions = Some(from_csv::vec(entry)?),
            Table::Crates => self.crates = Some(from_csv::vec(entry)?),
            Table::CrateDownloads => {
                let rows: Vec<csv_model::CrateDownloads> = from_csv::vec(entry)?;
                self.crate_downloads = Some(rows.into_iter().map(|r| (r.crate_id, r.downloads)).collect());
            }
            Table::VersionDownloads => {
                let dump_date = downloads::dump_date(&entry.path()?).ok_or_else(|| {
                    Error::Message("expected db dump files in a directory named after the dump's date".into())
                })?;
                self.version_downloads = Some(downloads::aggregate(entry, dump_date)?);
            }
        }
        Ok(())
    }

    pub fn complete(self) -> Result<Dump> {
        fn require<T>(table: Table, rows: Option<T>) -> Result<T> {
            rows.ok_or_else(|| Error::Message(format!("expected {}.csv in crates-io db dump", table.name())))
        }
        Ok(Dump {
            versions: require(Table::Versions, self.versions)?,
            crates: require(Table::Crates, self.crates)?,
            crate_downloads: require(Table::CrateDownloads, self.crate_downloads)?,
            version_downloads: require(Table::VersionDownloads, self.version_downloads)?,
        })
    }
}
