use serde_derive::Deserialize;

pub type Id = u32;

#[derive(Deserialize)]
pub struct Crate {
    pub id: Id,
    pub name: String,
}

#[derive(Deserialize)]
pub struct CrateDownloads {
    pub crate_id: Id,
    pub downloads: u64,
}

#[derive(Deserialize)]
pub struct VersionDownload {
    pub version_id: Id,
    pub downloads: u32,
    pub date: jiff::civil::Date,
}

fn deserialize_yanked<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::Deserialize;
    let val = std::borrow::Cow::<'de, str>::deserialize(deserializer)?;
    Ok(val == "t")
}

#[derive(Deserialize)]
pub struct Version {
    pub id: Id,
    pub crate_id: Id,
    pub crate_size: Option<u32>,
    #[serde(rename = "num")]
    pub semver: String,
    #[serde(deserialize_with = "deserialize_yanked", rename = "yanked")]
    pub is_yanked: bool,
}
