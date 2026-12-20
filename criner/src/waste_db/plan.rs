//! Which crate versions of the db-dump to measure.

use crate::Result;
use crate::model::db_dump;
use crate::utils::parse_semver;
use std::collections::HashMap;

/// A crate and the version of it to measure.
pub(super) struct Pending<'a> {
    pub(super) krate: &'a db_dump::Crate,
    pub(super) latest: &'a db_dump::CrateVersion,
}

pub(super) struct Plan<'a> {
    pub(super) pending: Vec<Pending<'a>>,
    /// How many of the crates looked at are measured at their latest version already.
    pub(super) current: usize,
}

/// What to measure of the first `limit` crates, given the version each crate was measured at.
pub(super) fn plan<'a>(
    crates: &'a [db_dump::Crate],
    limit: Option<usize>,
    done: &HashMap<String, String>,
) -> Result<Plan<'a>> {
    let mut pending = Vec::new();
    let mut current = 0;
    for krate in crates.iter().take(limit.unwrap_or(usize::MAX)) {
        let Some(latest) = latest_unyanked(krate)? else {
            continue;
        };
        if done.get(&krate.name).is_none_or(|version| *version != latest.semver) {
            pending.push(Pending { krate, latest });
        } else {
            current += 1;
        }
    }
    Ok(Plan { pending, current })
}

/// Summed over versions: right after a release most downloads still go to the one before.
pub(super) fn downloads_per_month(krate: &db_dump::Crate) -> Option<u64> {
    krate
        .versions
        .iter()
        .map(|v| v.downloads_last_30_days.map(u64::from))
        .sum()
}

/// The newest version that isn't yanked, a stable one if there is any.
fn latest_unyanked(krate: &db_dump::Crate) -> Result<Option<&db_dump::CrateVersion>> {
    let mut newest = None;
    for version in krate.versions.iter().rev().filter(|v| !v.is_yanked) {
        if parse_semver(&version.semver)?.pre.is_empty() {
            return Ok(Some(version));
        }
        newest.get_or_insert(version);
    }
    Ok(newest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::waste_db::fixtures::{krate, version};
    use rstest::rstest;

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
        assert_eq!(latest_unyanked(&krate).unwrap().map(|v| v.semver.as_str()), expected);
    }

    #[rstest]
    #[case::summed(&[Some(10), Some(5)], Some(15))]
    #[case::unknown_if_any_is(&[Some(10), None], None)]
    #[case::no_versions(&[], Some(0))]
    fn downloads_are_summed_over_versions(#[case] downloads: &[Option<u32>], #[case] expected: Option<u64>) {
        let versions = downloads.iter().map(|d| version("1.0.0", false, *d)).collect();

        assert_eq!(downloads_per_month(&krate("x", versions)), expected);
    }

    #[rstest]
    #[case::unmeasured(&[], None, 1, 0)]
    #[case::measured_at_the_latest(&[("a", "1.0.0")], None, 0, 1)]
    #[case::measured_at_an_older_version(&[("a", "0.9.0")], None, 1, 0)]
    #[case::beyond_the_limit(&[], Some(0), 0, 0)]
    fn only_crates_not_measured_at_their_latest_version_are_pending(
        #[case] done: &[(&str, &str)],
        #[case] limit: Option<usize>,
        #[case] pending: usize,
        #[case] current: usize,
    ) {
        let crates = [krate("a", vec![version("1.0.0", false, None)])];
        let done = done.iter().map(|(n, v)| (n.to_string(), v.to_string())).collect();

        let plan = plan(&crates, limit, &done).unwrap();

        assert_eq!((plan.pending.len(), plan.current), (pending, current));
    }

    #[test]
    fn the_limit_keeps_the_first_crates_that_have_a_version_to_measure() {
        let crates = [
            krate("a", vec![version("1.0.0", false, None)]),
            krate("gone", vec![version("1.0.0", true, None)]),
            krate("b", vec![version("1.0.0", false, None)]),
            krate("c", vec![version("1.0.0", false, None)]),
        ];

        let plan = plan(&crates, Some(3), &HashMap::new()).unwrap();

        assert_eq!(
            plan.pending.iter().map(|p| p.krate.name.as_str()).collect::<Vec<_>>(),
            ["a", "b"]
        );
    }

    #[test]
    fn a_version_that_is_no_semver_is_an_error_naming_it() {
        let crates = [krate("a", vec![version("latest", false, None)])];

        let err = plan(&crates, None, &HashMap::new()).err().unwrap();

        assert!(err.to_string().contains("latest"), "{err}");
    }
}
