use serde_derive::Deserialize;
use std::collections::BTreeMap;
use std::time::SystemTime;

type UserId = u32;
pub type Id = u32;
pub type GitHubId = i32;

#[derive(Deserialize, Default, Clone)]
pub struct Keyword {
    pub id: Id,
    #[serde(rename = "keyword")]
    pub name: String,
    // amount of crates using the keyword
    #[serde(rename = "crates_cnt")]
    pub crates_count: u32,
}

#[derive(Deserialize, Default, Clone)]
pub struct Category {
    pub id: Id,
    #[serde(rename = "category")]
    pub name: String,
    #[serde(rename = "crates_cnt")]
    pub crates_count: u32,
    pub description: String,
    pub path: String,
    pub slug: String,
}

#[derive(Deserialize)]
pub struct Crate {
    pub id: Id,
    pub name: String,
    #[serde(deserialize_with = "deserialize_timestamp")]
    pub created_at: SystemTime,
    #[serde(deserialize_with = "deserialize_timestamp")]
    pub updated_at: SystemTime,
    pub description: Option<String>,
    pub documentation: Option<String>,
    pub homepage: Option<String>,
    pub readme: Option<String>,
    pub repository: Option<String>,
}

#[derive(Deserialize)]
pub struct CrateDownloads {
    pub crate_id: Id,
    pub downloads: u64,
}

pub enum UserKind {
    User,
    Team,
}

#[derive(Deserialize)]
pub struct User {
    pub id: Id,
    // crates.io removed `gh_id` and renamed `gh_login` to `username` in users.csv
    #[serde(rename = "gh_id", default)]
    pub github_id: GitHubId,
    #[serde(rename = "gh_login", alias = "username")]
    pub github_login: String,
    pub name: Option<String>,
}

#[derive(Deserialize)]
pub struct Team {
    pub id: Id,
    #[serde(rename = "github_id")]
    pub github_id: GitHubId,
    #[serde(rename = "login")]
    pub github_login: String,
    pub name: Option<String>,
}

fn deserialize_owner_kind<'de, D>(deserializer: D) -> Result<UserKind, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::Deserialize;
    let val = u8::deserialize(deserializer)?;
    Ok(if val == 0 { UserKind::User } else { UserKind::Team })
}

fn deserialize_json_map<'de, D>(deserializer: D) -> Result<Vec<Feature>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::Deserialize;
    let val = std::borrow::Cow::<'de, str>::deserialize(deserializer)?;
    let val: BTreeMap<String, Vec<String>> = serde_json::from_str(&val).map_err(serde::de::Error::custom)?;
    Ok(val.into_iter().map(|(name, crates)| Feature { name, crates }).collect())
}

fn deserialize_yanked<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::Deserialize;
    let val = std::borrow::Cow::<'de, str>::deserialize(deserializer)?;
    Ok(val == "t")
}

fn deserialize_timestamp<'de, D>(deserializer: D) -> Result<SystemTime, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::Deserialize;
    let val = std::borrow::Cow::<'de, str>::deserialize(deserializer)?;
    val.parse::<jiff::Timestamp>()
        .and_then(SystemTime::try_from)
        .map_err(serde::de::Error::custom)
}

#[derive(Deserialize)]
pub struct VersionDownload {
    pub version_id: Id,
    pub downloads: u32,
    pub date: jiff::civil::Date,
}

pub struct Feature {
    pub name: String,
    /// The crates the feature depends on
    pub crates: Vec<String>,
}

#[derive(Deserialize)]
pub struct Version {
    pub id: Id,
    pub crate_id: Id,
    pub crate_size: Option<u32>,
    #[serde(deserialize_with = "deserialize_timestamp")]
    pub created_at: SystemTime,
    #[serde(deserialize_with = "deserialize_timestamp")]
    pub updated_at: SystemTime,
    pub downloads: u32,
    #[serde(deserialize_with = "deserialize_json_map")]
    pub features: Vec<Feature>,
    pub license: String,
    #[serde(rename = "num")]
    pub semver: String,
    pub published_by: Option<UserId>,
    #[serde(deserialize_with = "deserialize_yanked", rename = "yanked")]
    pub is_yanked: bool,
}

#[derive(Deserialize)]
pub struct CrateOwner {
    pub crate_id: Id,
    pub created_by: Option<UserId>,
    pub owner_id: UserId,
    #[serde(deserialize_with = "deserialize_owner_kind")]
    pub owner_kind: UserKind,
}

#[derive(Deserialize)]
pub struct CratesCategory {
    pub category_id: Id,
    pub crate_id: Id,
}

#[derive(Deserialize)]
pub struct CratesKeyword {
    pub keyword_id: Id,
    pub crate_id: Id,
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;
    use std::time::Duration;

    #[derive(Deserialize)]
    struct Row {
        #[serde(deserialize_with = "deserialize_timestamp")]
        t: SystemTime,
    }

    #[rstest]
    #[case("2015-10-21 11:48:14.991765+00", 1445428094, 991_765_000)]
    #[case("2017-10-29 06:27:11+00", 1509258431, 0)]
    fn timestamps_are_read_as_utc(#[case] value: &str, #[case] secs: u64, #[case] nanos: u32) {
        let csv = format!("t\n{value}\n");
        let row: Row = csv::Reader::from_reader(csv.as_bytes())
            .deserialize()
            .next()
            .unwrap()
            .unwrap();
        assert_eq!(row.t, SystemTime::UNIX_EPOCH + Duration::new(secs, nanos));
    }
}
