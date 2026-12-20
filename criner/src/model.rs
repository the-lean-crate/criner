pub mod db_dump {
    use serde_derive::{Deserialize, Serialize};
    use std::time::SystemTime;

    pub type Id = u32;
    pub type GitHubId = i32;

    /// Identifies a kind of actor
    #[derive(Clone, Copy, Serialize, Deserialize, Ord, PartialOrd, Eq, PartialEq, Debug)]
    pub enum ActorKind {
        User,
        Team,
    }

    #[derive(Clone, Serialize, Deserialize, Ord, PartialOrd, Eq, PartialEq, Debug)]
    pub struct Actor {
        /// The id used by crates.io
        pub crates_io_id: Id,
        /// Whether actor is a user or a team
        pub kind: ActorKind,
        /// The ID identifying a user on GitHub
        pub github_id: GitHubId,
        /// The GitHUb login name
        pub github_login: String,
        /// The users given name
        pub name: Option<String>,
    }

    #[derive(Clone, Serialize, Deserialize, Ord, PartialOrd, Eq, PartialEq, Debug)]
    pub struct Feature {
        /// The name of the feature
        pub name: String,
        /// The crates the feature depends on
        pub crates: Vec<String>,
    }

    /// A crate version from the crates-io db dump, containing additional meta data
    #[derive(Clone, Serialize, Deserialize, Ord, PartialOrd, Eq, PartialEq, Debug)]
    pub struct CrateVersion {
        /// The size of the crate in bytes, compressed
        pub crate_size: Option<u32>,
        /// The time when the first crate version was published
        pub created_at: SystemTime,
        /// The time at which the most recent create version was published
        pub updated_at: SystemTime,
        /// The amount of downloads of all create version in all time
        pub downloads: u32,
        /// Features specified in Cargo.toml
        pub features: Vec<Feature>,
        /// The license type
        pub license: String,
        /// The semantic version associated with this version
        pub semver: String,
        /// The actor that published the version
        pub published_by: Option<Actor>,
        /// If true, the version was yanked
        pub is_yanked: bool,
        #[serde(default)]
        pub downloads_last_30_days: Option<u32>,
        #[serde(default)]
        pub downloads_last_90_days: Option<u32>,
    }

    #[derive(Clone, Serialize, Deserialize, Ord, PartialOrd, Eq, PartialEq, Debug)]
    pub struct Keyword {
        pub name: String,
        /// The amount of crates using this keyword
        pub crates_count: u32,
    }

    #[derive(Clone, Serialize, Deserialize, Ord, PartialOrd, Eq, PartialEq, Debug)]
    pub struct Category {
        pub name: String,
        /// The amount of crates using this keyword
        pub crates_count: u32,
        pub description: String,
        pub path: String,
        pub slug: String,
    }

    /// Everything crates.io knows about a crate in one neat package
    #[derive(Clone, Serialize, Deserialize, Ord, PartialOrd, Eq, PartialEq, Debug)]
    pub struct Crate {
        pub name: String,
        /// The time at which this record was updated, i.e. how recent it is.
        pub stored_at: SystemTime,
        pub created_at: SystemTime,
        pub updated_at: SystemTime,
        pub description: Option<String>,
        pub documentation: Option<String>,
        pub downloads: u64,
        pub homepage: Option<String>,
        pub readme: Option<String>,
        pub repository: Option<String>,
        /// Versions, sorted by semantic version
        pub versions: Vec<CrateVersion>,
        pub keywords: Vec<Keyword>,
        pub categories: Vec<Category>,
        pub created_by: Option<Actor>,
        pub owners: Vec<Actor>,
    }

    #[cfg(test)]
    mod tests {
        use super::CrateVersion;
        use serde_derive::Serialize;
        use std::time::SystemTime;

        #[derive(Serialize)]
        struct OldCrateVersion {
            crate_size: Option<u32>,
            created_at: SystemTime,
            updated_at: SystemTime,
            downloads: u32,
            features: Vec<()>,
            license: String,
            semver: String,
            published_by: Option<()>,
            is_yanked: bool,
        }

        // rows stored before the download fields existed stay in the db until the next dump ingest
        #[test]
        fn old_shaped_blobs_decode_with_new_fields_as_none() {
            let old = OldCrateVersion {
                crate_size: Some(123),
                created_at: SystemTime::UNIX_EPOCH,
                updated_at: SystemTime::UNIX_EPOCH,
                downloads: 42,
                features: Vec::new(),
                license: "MIT".into(),
                semver: "1.0.0".into(),
                published_by: None,
                is_yanked: false,
            };
            let bytes = rmp_serde::to_vec(&old).unwrap();
            let decoded: CrateVersion = rmp_serde::from_slice(&bytes).unwrap();
            assert_eq!(decoded.downloads, 42);
            assert_eq!(decoded.downloads_last_30_days, None);
            assert_eq!(decoded.downloads_last_90_days, None);
        }
    }
}
