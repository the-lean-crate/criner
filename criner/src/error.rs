pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Message(String),
    #[error("{version:?} is not a semantic version, not even without its prerelease and build parts: {source}")]
    Semver { version: String, source: semver::Error },
    #[error("a crate has the keyword {0}, which the dump does not have")]
    UnknownKeyword(u32),
    #[error("a crate has the category {0}, which the dump does not have")]
    UnknownCategory(u32),
    #[error("{0:?} cannot be joined to the base url")]
    Path(String),
    #[error("{}: {source}", path.display())]
    Migrate {
        path: std::path::PathBuf,
        source: rusqlite_migration::Error,
    },
    #[error("a task measuring a crate stopped: {0}")]
    Join(#[from] tokio::task::JoinError),
    #[error(transparent)]
    RmpSerdeEncode(#[from] rmp_serde::encode::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Reqwest(#[from] reqwest::Error),
    #[error(transparent)]
    ReqwestMiddleware(#[from] reqwest_middleware::Error),
    #[error(transparent)]
    Rusqlite(#[from] rusqlite::Error),
    #[error(transparent)]
    Csv(#[from] csv::Error),
}
