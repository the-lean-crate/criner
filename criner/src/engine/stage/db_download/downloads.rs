//! Per-version download counts, summed from the dump's `version_downloads.csv`.

use super::{csv_model, from_csv};
use crate::Error;
use std::collections::BTreeMap;

const RECENT: jiff::SignedDuration = jiff::SignedDuration::from_hours(30 * 24);

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Downloads {
    pub last_30_days: u32,
    pub last_90_days: u32,
}

pub type ByVersionId = BTreeMap<csv_model::Id, Downloads>;

/// From the dated directory the files are in, like `2026-12-10-020017/data/versions.csv`.
pub fn dump_date(entry_path: &std::path::Path) -> Option<jiff::civil::Date> {
    let dir = entry_path.components().next()?.as_os_str().to_str()?;
    dir.get(..10)?.parse().ok()
}

pub fn aggregate(
    rd: impl std::io::Read,
    dump_date: jiff::civil::Date,
    progress: &mut prodash::tree::Item,
) -> crate::Result<ByVersionId> {
    let mut decode = progress.add_child("decoding");
    decode.init(None, Some("version_downloads".into()));
    let cutoff = dump_date
        .checked_sub(RECENT)
        .map_err(|err| Error::Message(format!("30 days before the dump date {dump_date}: {err}")))?;
    let mut by_version = ByVersionId::new();
    from_csv::records(rd, &mut decode, |row: csv_model::VersionDownload| {
        let sum = by_version.entry(row.version_id).or_default();
        sum.last_90_days += row.downloads;
        if row.date >= cutoff {
            sum.last_30_days += row.downloads;
        }
    })?;
    decode.info(format!(
        "Aggregated download counts for {} versions into memory",
        by_version.len()
    ));
    Ok(by_version)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("2026-12-10-020017/data/versions.csv", Some(jiff::civil::date(2026, 12, 10)))]
    #[case("2026-12-10-020017/export.sql", Some(jiff::civil::date(2026, 12, 10)))]
    #[case("data/versions.csv", None)]
    fn the_dump_date_is_the_name_of_the_dated_directory(
        #[case] path: &str,
        #[case] expected: Option<jiff::civil::Date>,
    ) {
        assert_eq!(dump_date(std::path::Path::new(path)), expected);
    }
}
