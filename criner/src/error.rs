use std::{fmt, time};

#[derive(Debug)]
pub struct FormatDeadline(pub time::SystemTime);

impl fmt::Display for FormatDeadline {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> std::result::Result<(), fmt::Error> {
        let now = time::SystemTime::now();
        write!(
            f,
            "{} ago at {}",
            humantime::format_duration(now.duration_since(self.0).unwrap_or_default()),
            humantime::format_rfc3339(now)
        )
    }
}

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Bug(&'static str),
    #[error("{0}")]
    Message(String),
    #[error("{0}")]
    InvalidHeader(&'static str),
    #[error("{0}")]
    HttpStatus(http::StatusCode),
    #[error("Stopped computation as deadline was reached {0}.")]
    DeadlineExceeded(FormatDeadline),
    #[error("Interrupt or termination signal received")]
    Interrupted,
    #[error("{1} - timeout after {0:?}.")]
    Timeout(std::time::Duration, String),
    #[error(transparent)]
    RmpSerdeEncode(#[from] rmp_serde::encode::Error),
    #[error(transparent)]
    Git2(#[from] git2::Error),
    #[error(transparent)]
    IndexDiffInit(#[from] crates_index_diff::index::init::Error),
    #[error(transparent)]
    IndexDiffChanges(#[from] crates_index_diff::index::diff::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    FromUtf8(#[from] std::string::FromUtf8Error),
    #[error(transparent)]
    Reqwest(#[from] reqwest::Error),
    #[error(transparent)]
    ReqwestMiddleware(#[from] reqwest_middleware::Error),
    #[error(transparent)]
    ParseInt(#[from] std::num::ParseIntError),
    #[error(transparent)]
    Rusqlite(#[from] rusqlite::Error),
    #[error(transparent)]
    GlobSet(#[from] globset::Error),
    #[error(transparent)]
    Horrorshow(#[from] horrorshow::Error),
    #[error(transparent)]
    SystemTime(#[from] std::time::SystemTimeError),
    #[error(transparent)]
    StripPrefixError(#[from] std::path::StripPrefixError),
    #[error(transparent)]
    Csv(#[from] csv::Error),
    #[error(transparent)]
    GlobPattern(#[from] glob::PatternError),
    #[error(transparent)]
    Glob(#[from] glob::GlobError),
    #[error("{0}: Sending into a closed channel")]
    ChannelSendMessage(&'static str),
}

impl Error {
    pub fn send_msg<T>(msg: &'static str) -> impl FnOnce(async_channel::SendError<T>) -> Error {
        move |_err| Error::ChannelSendMessage(msg)
    }
}
