//! The crates.io file server, which asks bots to identify themselves: https://crates.io/data-access
//! Requests that fail in a way that may pass, like a rate limit or a server error, are retried with backoff.

use crate::Result;
use futures_util::TryStreamExt;
use reqwest::Url;
use reqwest_middleware::{ClientBuilder, ClientWithMiddleware};
use reqwest_retry::{RetryTransientMiddleware, policies::ExponentialBackoff};
use std::ops::RangeInclusive;
use std::time::Duration;
use tokio::io::AsyncWrite;
use tokio_util::io::StreamReader;

pub struct Config {
    pub base_url: Url,
    pub connect_timeout: Duration,
    pub chunk_read_timeout: Duration,
    pub retries: u32,
    pub retry_delay: RangeInclusive<Duration>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            base_url: "https://static.crates.io".parse().expect("valid statically known url"),
            connect_timeout: Duration::from_secs(10),
            chunk_read_timeout: Duration::from_secs(30),
            retries: 5,
            retry_delay: Duration::from_secs(1)..=Duration::from_secs(60),
        }
    }
}

pub struct CratesIo {
    client: ClientWithMiddleware,
    base_url: Url,
}

impl CratesIo {
    /// `contact` is how crates.io can reach whoever runs this, like an email.
    pub fn new(contact: &str, config: Config) -> Result<Self> {
        let user_agent = format!(
            "criner/{} (+https://github.com/the-lean-crate/criner; contact: {})",
            env!("CARGO_PKG_VERSION"),
            contact
        );
        let retries = ExponentialBackoff::builder()
            .retry_bounds(*config.retry_delay.start(), *config.retry_delay.end())
            .build_with_max_retries(config.retries);
        Ok(CratesIo {
            client: ClientBuilder::new(
                reqwest::Client::builder()
                    .user_agent(user_agent)
                    .gzip(true)
                    .connect_timeout(config.connect_timeout)
                    .read_timeout(config.chunk_read_timeout)
                    .build()?,
            )
            .with(RetryTransientMiddleware::new_with_policy(retries))
            .build(),
            base_url: config.base_url,
        })
    }

    pub async fn crate_file(&self, name: &str, version: &str) -> Result<Vec<u8>> {
        let response = self.get(&format!("crates/{name}/{name}-{version}.crate")).await?;
        Ok(response.bytes().await?.to_vec())
    }

    pub async fn db_dump(&self, mut to: impl AsyncWrite + Unpin) -> Result<()> {
        let body = self.get("db-dump.tar.gz").await?.bytes_stream();
        tokio::io::copy(&mut StreamReader::new(body.map_err(std::io::Error::other)), &mut to).await?;
        Ok(())
    }

    async fn get(&self, path: &str) -> Result<reqwest::Response> {
        let url = self
            .base_url
            .join(path)
            .expect("a path that starts with a fixed name is relative");
        Ok(self.client.get(url).send().await?.error_for_status()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;
    use wiremock::matchers::{header_regex, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    const RETRIES: u32 = 5;

    async fn crates_io() -> (MockServer, CratesIo) {
        let server = MockServer::start().await;
        let millisecond = Duration::from_millis(1);
        let config = Config {
            base_url: server.uri().parse().unwrap(),
            connect_timeout: millisecond * 50,
            chunk_read_timeout: millisecond * 50,
            retries: RETRIES,
            retry_delay: millisecond..=millisecond,
        };
        (server, CratesIo::new("me@example.com", config).unwrap())
    }

    async fn answer(server: &MockServer, response: ResponseTemplate, calls: u64) {
        Mock::given(method("GET"))
            .respond_with(response)
            .expect(calls)
            .mount(server)
            .await;
    }

    #[tokio::test]
    async fn a_crate_is_fetched_by_its_route_and_the_requester_is_named() {
        let (server, crates_io) = crates_io().await;
        Mock::given(path("/crates/foo/foo-1.0.0.crate"))
            .and(header_regex("user-agent", r"^criner/.* contact: me@example\.com\)$"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes("the crate"))
            .expect(1)
            .mount(&server)
            .await;

        assert_eq!(crates_io.crate_file("foo", "1.0.0").await.unwrap(), b"the crate");
    }

    #[tokio::test]
    async fn the_db_dump_is_written_out() {
        let (server, crates_io) = crates_io().await;
        answer(&server, ResponseTemplate::new(200).set_body_bytes("the dump"), 1).await;

        let mut written = Vec::new();
        crates_io.db_dump(&mut written).await.unwrap();
        assert_eq!(written, b"the dump");
    }

    #[tokio::test]
    async fn a_rate_limit_is_waited_out() {
        let (server, crates_io) = crates_io().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(429))
            .up_to_n_times(2)
            .with_priority(1)
            .expect(2)
            .mount(&server)
            .await;
        answer(&server, ResponseTemplate::new(200).set_body_bytes("the crate"), 1).await;

        assert_eq!(crates_io.crate_file("foo", "1.0.0").await.unwrap(), b"the crate");
    }

    #[rstest]
    #[case::missing(ResponseTemplate::new(404), 1)]
    #[case::failing(ResponseTemplate::new(503), RETRIES as u64 + 1)]
    #[case::stalling(ResponseTemplate::new(200).set_delay(Duration::from_secs(5)), RETRIES as u64 + 1)]
    #[tokio::test]
    async fn a_failed_request_is_retried_only_when_it_may_pass(#[case] response: ResponseTemplate, #[case] calls: u64) {
        let (server, crates_io) = crates_io().await;
        answer(&server, response, calls).await;

        assert!(crates_io.crate_file("foo", "1.0.0").await.is_err());
    }
}
