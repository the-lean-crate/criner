//! The csv tables of the crates.io db-dump that we read, and the typed contents of each.

use super::{csv_model, downloads, from_csv};
use crate::{Error, Result};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug)]
pub enum Table {
    Teams,
    Categories,
    Versions,
    Keywords,
    Users,
    Crates,
    CrateOwners,
    CratesCategories,
    CratesKeywords,
    CrateDownloads,
    VersionDownloads,
}

impl Table {
    const ALL: [Table; 11] = [
        Table::Teams,
        Table::Categories,
        Table::Versions,
        Table::Keywords,
        Table::Users,
        Table::Crates,
        Table::CrateOwners,
        Table::CratesCategories,
        Table::CratesKeywords,
        Table::CrateDownloads,
        Table::VersionDownloads,
    ];

    fn name(self) -> &'static str {
        match self {
            Table::Teams => "teams",
            Table::Categories => "categories",
            Table::Versions => "versions",
            Table::Keywords => "keywords",
            Table::Users => "users",
            Table::Crates => "crates",
            Table::CrateOwners => "crate_owners",
            Table::CratesCategories => "crates_categories",
            Table::CratesKeywords => "crates_keywords",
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
    teams: Option<BTreeMap<csv_model::Id, csv_model::Team>>,
    categories: Option<BTreeMap<csv_model::Id, csv_model::Category>>,
    versions: Option<Vec<csv_model::Version>>,
    keywords: Option<BTreeMap<csv_model::Id, csv_model::Keyword>>,
    users: Option<BTreeMap<csv_model::Id, csv_model::User>>,
    crates: Option<Vec<csv_model::Crate>>,
    crate_owners: Option<Vec<csv_model::CrateOwner>>,
    crates_categories: Option<Vec<csv_model::CratesCategory>>,
    crates_keywords: Option<Vec<csv_model::CratesKeyword>>,
    crate_downloads: Option<BTreeMap<csv_model::Id, u64>>,
    version_downloads: Option<downloads::ByVersionId>,
}

pub struct Dump {
    pub teams: BTreeMap<csv_model::Id, csv_model::Team>,
    pub categories: BTreeMap<csv_model::Id, csv_model::Category>,
    pub versions: Vec<csv_model::Version>,
    pub keywords: BTreeMap<csv_model::Id, csv_model::Keyword>,
    pub users: BTreeMap<csv_model::Id, csv_model::User>,
    pub crates: Vec<csv_model::Crate>,
    pub crate_owners: Vec<csv_model::CrateOwner>,
    pub crates_categories: Vec<csv_model::CratesCategory>,
    pub crates_keywords: Vec<csv_model::CratesKeyword>,
    pub crate_downloads: BTreeMap<csv_model::Id, u64>,
    pub version_downloads: downloads::ByVersionId,
}

impl Tables {
    pub fn read(
        &mut self,
        table: Table,
        entry: tar::Entry<'_, impl std::io::Read>,
        progress: &mut prodash::tree::Item,
    ) -> Result<()> {
        let name = table.name();
        match table {
            Table::Teams => self.teams = Some(from_csv::mapping(entry, name, progress)?),
            Table::Categories => self.categories = Some(from_csv::mapping(entry, name, progress)?),
            Table::Versions => self.versions = Some(from_csv::vec(entry, name, progress)?),
            Table::Keywords => self.keywords = Some(from_csv::mapping(entry, name, progress)?),
            Table::Users => self.users = Some(from_csv::mapping(entry, name, progress)?),
            Table::Crates => self.crates = Some(from_csv::vec(entry, name, progress)?),
            Table::CrateOwners => self.crate_owners = Some(from_csv::vec(entry, name, progress)?),
            Table::CratesCategories => self.crates_categories = Some(from_csv::vec(entry, name, progress)?),
            Table::CratesKeywords => self.crates_keywords = Some(from_csv::vec(entry, name, progress)?),
            Table::CrateDownloads => {
                let rows: Vec<csv_model::CrateDownloads> = from_csv::vec(entry, name, progress)?;
                self.crate_downloads = Some(rows.into_iter().map(|r| (r.crate_id, r.downloads)).collect());
            }
            Table::VersionDownloads => {
                let dump_date = downloads::dump_date(&entry.path()?).ok_or_else(|| {
                    Error::Message("expected db dump files in a directory named after the dump's date".into())
                })?;
                self.version_downloads = Some(downloads::aggregate(entry, dump_date, progress)?);
            }
        }
        Ok(())
    }

    pub fn complete(self) -> Result<Dump> {
        fn require<T>(table: Table, rows: Option<T>) -> Result<T> {
            rows.ok_or_else(|| Error::Message(format!("expected {}.csv in crates-io db dump", table.name())))
        }
        Ok(Dump {
            teams: require(Table::Teams, self.teams)?,
            categories: require(Table::Categories, self.categories)?,
            versions: require(Table::Versions, self.versions)?,
            keywords: require(Table::Keywords, self.keywords)?,
            users: require(Table::Users, self.users)?,
            crates: require(Table::Crates, self.crates)?,
            crate_owners: require(Table::CrateOwners, self.crate_owners)?,
            crates_categories: require(Table::CratesCategories, self.crates_categories)?,
            crates_keywords: require(Table::CratesKeywords, self.crates_keywords)?,
            crate_downloads: require(Table::CrateDownloads, self.crate_downloads)?,
            version_downloads: require(Table::VersionDownloads, self.version_downloads)?,
        })
    }
}
