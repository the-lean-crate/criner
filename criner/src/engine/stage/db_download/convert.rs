use super::{csv_model, downloads::ByVersionId};
use crate::{Result, model::db_dump, utils::parse_semver};
use std::collections::BTreeMap;

pub fn into_versions_by_crate_id(
    versions: Vec<csv_model::Version>,
    downloads_by_version_id: &ByVersionId,
) -> BTreeMap<db_dump::Id, Vec<db_dump::CrateVersion>> {
    let mut by_crate_id = BTreeMap::<_, Vec<_>>::new();
    for version in versions {
        let csv_model::Version {
            id,
            crate_id,
            crate_size,
            semver,
            is_yanked,
        } = version;
        by_crate_id.entry(crate_id).or_default().push(db_dump::CrateVersion {
            crate_size,
            semver,
            is_yanked,
            downloads_last_30_days: Some(downloads_by_version_id.get(&id).copied().unwrap_or_default()),
        });
    }
    by_crate_id
}

pub fn into_crates(
    crates: Vec<csv_model::Crate>,
    mut versions_by_crate_id: BTreeMap<db_dump::Id, Vec<db_dump::CrateVersion>>,
    downloads_by_crate_id: BTreeMap<csv_model::Id, u64>,
) -> Result<Vec<db_dump::Crate>> {
    let mut converted = Vec::with_capacity(crates.len());
    for csv_model::Crate { id, name } in crates {
        let Some(versions) = versions_by_crate_id.remove(&id) else {
            tracing::warn!("skipped crate {id} without any version");
            continue;
        };
        let mut versions = versions
            .into_iter()
            .map(|v| Ok((parse_semver(&v.semver)?, v)))
            .collect::<Result<Vec<_>>>()?;
        versions.sort_by(|(a, _), (b, _)| a.cmp(b));
        converted.push(db_dump::Crate {
            name,
            downloads: downloads_by_crate_id.get(&id).copied().unwrap_or(0),
            versions: versions.into_iter().map(|(_, v)| v).collect(),
        });
    }
    Ok(converted)
}
