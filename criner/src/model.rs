pub mod db_dump {
    use serde_derive::{Deserialize, Serialize};

    pub type Id = u32;

    /// What mining needs to know of a crate in the crates.io db-dump.
    #[derive(Clone, Serialize, Deserialize, Eq, PartialEq, Debug)]
    pub struct Crate {
        pub name: String,
        pub downloads: u64,
        /// Sorted by semantic version
        pub versions: Vec<CrateVersion>,
    }

    #[derive(Clone, Serialize, Deserialize, Eq, PartialEq, Debug)]
    pub struct CrateVersion {
        /// The size of the crate in bytes, compressed
        pub crate_size: Option<u32>,
        pub semver: String,
        pub is_yanked: bool,
        pub downloads_last_30_days: Option<u32>,
    }
}
