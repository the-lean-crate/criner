use super::csv_model;
use crate::{Error, Result, model::db_dump, utils::parse_semver};
use std::collections::BTreeMap;
use std::time::SystemTime;

impl From<csv_model::User> for db_dump::Actor {
    fn from(
        csv_model::User {
            id,
            github_id,
            github_login,
            name,
        }: csv_model::User,
    ) -> Self {
        db_dump::Actor {
            crates_io_id: id,
            kind: db_dump::ActorKind::User,
            github_id,
            github_login,
            name,
        }
    }
}

impl From<csv_model::Team> for db_dump::Actor {
    fn from(
        csv_model::Team {
            id,
            github_id,
            github_login,
            name,
        }: csv_model::Team,
    ) -> Self {
        db_dump::Actor {
            crates_io_id: id,
            kind: db_dump::ActorKind::Team,
            github_id,
            github_login,
            name,
        }
    }
}

impl From<csv_model::Version> for db_dump::CrateVersion {
    fn from(
        csv_model::Version {
            id: _,
            crate_id: _,
            crate_size,
            created_at,
            updated_at,
            downloads,
            features,
            license,
            semver,
            published_by: _,
            is_yanked,
        }: csv_model::Version,
    ) -> Self {
        db_dump::CrateVersion {
            crate_size,
            created_at,
            updated_at,
            downloads,
            features: features
                .into_iter()
                .map(|f| db_dump::Feature {
                    name: f.name,
                    crates: f.crates,
                })
                .collect(),
            license,
            semver,
            published_by: None,
            is_yanked,
            downloads_last_30_days: None,
            downloads_last_90_days: None,
        }
    }
}

impl From<csv_model::Crate> for db_dump::Crate {
    fn from(
        csv_model::Crate {
            id: _,
            name,
            created_at,
            updated_at,
            description,
            documentation,
            homepage,
            readme,
            repository,
        }: csv_model::Crate,
    ) -> Self {
        db_dump::Crate {
            versions: Vec::new(),
            keywords: Vec::new(),
            categories: Vec::new(),
            owners: Vec::new(),
            stored_at: SystemTime::UNIX_EPOCH,
            created_by: None,
            name,
            created_at,
            updated_at,
            description,
            documentation,
            downloads: 0,
            homepage,
            readme,
            repository,
        }
    }
}

impl From<csv_model::Keyword> for db_dump::Keyword {
    fn from(
        csv_model::Keyword {
            id: _,
            name,
            crates_count,
        }: csv_model::Keyword,
    ) -> Self {
        db_dump::Keyword { name, crates_count }
    }
}

impl From<csv_model::Category> for db_dump::Category {
    fn from(
        csv_model::Category {
            id: _,
            name,
            crates_count,
            description,
            path,
            slug,
        }: csv_model::Category,
    ) -> Self {
        db_dump::Category {
            name,
            crates_count,
            description,
            path,
            slug,
        }
    }
}

impl From<csv_model::UserKind> for db_dump::ActorKind {
    fn from(v: csv_model::UserKind) -> Self {
        match v {
            csv_model::UserKind::User => db_dump::ActorKind::User,
            csv_model::UserKind::Team => db_dump::ActorKind::Team,
        }
    }
}

pub fn into_actors_by_id(
    users: BTreeMap<csv_model::Id, csv_model::User>,
    teams: BTreeMap<csv_model::Id, csv_model::Team>,
) -> BTreeMap<(db_dump::Id, db_dump::ActorKind), db_dump::Actor> {
    let mut map = BTreeMap::new();

    for (id, actor) in users.into_iter() {
        let actor: db_dump::Actor = actor.into();
        map.insert((id, actor.kind), actor);
    }

    for (id, actor) in teams.into_iter() {
        let actor: db_dump::Actor = actor.into();
        map.insert((id, actor.kind), actor);
    }

    map
}

pub fn into_versions_by_crate_id(
    mut versions: Vec<csv_model::Version>,
    actors: &BTreeMap<(db_dump::Id, db_dump::ActorKind), db_dump::Actor>,
    downloads_by_version_id: &super::downloads::ByVersionId,
) -> BTreeMap<db_dump::Id, Vec<db_dump::CrateVersion>> {
    versions.sort_by_key(|v| v.id);

    let mut version_by_id = BTreeMap::new();
    for version in versions.into_iter() {
        let crate_id = version.crate_id;
        let published_by = version.published_by;
        let version_id = version.id;
        let mut version: db_dump::CrateVersion = version.into();
        version.published_by =
            published_by.and_then(|user_id| actors.get(&(user_id, db_dump::ActorKind::User)).cloned());
        // the csv only has rows for days with downloads, so no row means none, not unknown
        let downloads = downloads_by_version_id.get(&version_id).copied().unwrap_or_default();
        version.downloads_last_30_days = Some(downloads.last_30_days);
        version.downloads_last_90_days = Some(downloads.last_90_days);
        version_by_id.insert(version_id, (crate_id, version));
    }

    let mut map = BTreeMap::new();
    for (_, (crate_id, version)) in version_by_id.into_iter() {
        map.entry(crate_id).or_insert_with(Vec::new).push(version);
    }
    map
}

#[expect(clippy::too_many_arguments)]
pub fn into_crates(
    crates: Vec<csv_model::Crate>,
    keywords_by_id: BTreeMap<csv_model::Id, csv_model::Keyword>,
    crates_keywords: Vec<csv_model::CratesKeyword>,
    categories_by_id: BTreeMap<csv_model::Id, csv_model::Category>,
    crates_categories: Vec<csv_model::CratesCategory>,
    actors_by_id: BTreeMap<(db_dump::Id, db_dump::ActorKind), db_dump::Actor>,
    crate_owners: Vec<csv_model::CrateOwner>,
    mut versions_by_crate_id: BTreeMap<db_dump::Id, Vec<db_dump::CrateVersion>>,
    downloads_by_crate_id: BTreeMap<csv_model::Id, u64>,
) -> Result<Vec<db_dump::Crate>> {
    let mut crate_by_id = BTreeMap::new();
    for krate in crates.into_iter() {
        let crate_id = krate.id;
        let mut krate: db_dump::Crate = krate.into();
        let versions: Vec<_> = std::mem::take(match versions_by_crate_id.get_mut(&crate_id) {
            Some(val) => val,
            None => {
                tracing::warn!("skipped crate {crate_id} without any version");
                continue;
            }
        });
        let mut versions = versions
            .into_iter()
            .map(|v| Ok((parse_semver(&v.semver)?, v)))
            .collect::<Result<Vec<_>>>()?;
        versions.sort_by(|(a, _), (b, _)| a.cmp(b));
        krate.versions = versions.into_iter().map(|(_, v)| v).collect();
        krate.downloads = downloads_by_crate_id.get(&crate_id).copied().unwrap_or(0);
        crate_by_id.insert(crate_id, krate);
    }
    drop(versions_by_crate_id);

    for csv_model::CratesKeyword { keyword_id, crate_id } in crates_keywords.into_iter() {
        match crate_by_id.get_mut(&crate_id) {
            Some(val) => val,
            None => continue,
        }
        .keywords
        .push(
            keywords_by_id
                .get(&keyword_id)
                .ok_or(Error::UnknownKeyword(keyword_id))?
                .to_owned()
                .into(),
        )
    }

    for csv_model::CratesCategory { category_id, crate_id } in crates_categories.into_iter() {
        match crate_by_id.get_mut(&crate_id) {
            Some(val) => val,
            None => continue,
        }
        .categories
        .push(
            categories_by_id
                .get(&category_id)
                .ok_or(Error::UnknownCategory(category_id))?
                .to_owned()
                .into(),
        )
    }

    for csv_model::CrateOwner {
        crate_id,
        created_by,
        owner_id,
        owner_kind,
    } in crate_owners.into_iter()
    {
        if let Some(owner) = actors_by_id.get(&(owner_id, owner_kind.into())).map(ToOwned::to_owned) {
            let created_by = created_by.and_then(|id| actors_by_id.get(&(id, db_dump::ActorKind::User)).cloned());
            let krate = match crate_by_id.get_mut(&crate_id) {
                Some(val) => val,
                None => {
                    tracing::warn!("skipped owner of crate {crate_id}, which does not exist");
                    continue;
                }
            };
            if krate.created_by.is_none() {
                krate.created_by = created_by;
            }
            krate.owners.push(owner);
        }
    }

    Ok(crate_by_id.into_values().collect())
}
