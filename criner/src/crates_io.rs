//! The crates.io file server, which asks bots to identify themselves: https://crates.io/data-access
//! Requests that fail in a way that may pass, like a rate limit or a server error, are retried with backoff.

use crate::Error;
use crate::Result;
use http::Extensions;
pub use reqwest::Url;
use reqwest::header::{ETAG, HeaderMap, IF_RANGE, RANGE, RETRY_AFTER};
use reqwest::{Request, Response, StatusCode};
use reqwest_middleware::{ClientBuilder, ClientWithMiddleware, Middleware, Next};
use reqwest_retry::{RetryTransientMiddleware, policies::ExponentialBackoff};
use std::ops::RangeInclusive;
use std::time::Duration;
use tokio::io::{AsyncWrite, AsyncWriteExt};

/// Where crates.io publishes its db-dump.
pub const DB_DUMP_URL: &str = "https://static.crates.io/db-dump.tar.gz";

pub(crate) struct Config {
    pub base_url: Url,
    pub connect_timeout: Duration,
    pub chunk_read_timeout: Duration,
    pub retries: u32,
    pub retry_delay: RangeInclusive<Duration>,
    pub backoff_base: u32,
    pub max_retry_after: Duration,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            base_url: "https://static.crates.io".parse().expect("valid statically known url"),
            connect_timeout: Duration::from_secs(10),
            chunk_read_timeout: Duration::from_secs(30),
            retries: 3,
            retry_delay: Duration::from_secs(1)..=Duration::from_secs(15),
            backoff_base: 5,
            max_retry_after: Duration::from_secs(60),
        }
    }
}

pub(crate) struct Client {
    client: ClientWithMiddleware,
    base_url: Url,
    retries: u32,
}

struct LogAttempts;

#[async_trait::async_trait]
impl Middleware for LogAttempts {
    async fn handle(
        &self,
        request: Request,
        extensions: &mut Extensions,
        next: Next<'_>,
    ) -> reqwest_middleware::Result<Response> {
        let response = next
            .run(request, extensions)
            .await
            .inspect_err(|err| tracing::warn!("{err}, may be tried again"))?;
        let (url, status) = (response.url(), response.status());
        if status.is_success() {
            tracing::trace!("{url}: {status}");
        } else if status.is_server_error() || status == StatusCode::TOO_MANY_REQUESTS {
            tracing::warn!("{url}: {status}, may be tried again");
        } else {
            tracing::debug!("{url}: {status}");
        }
        Ok(response)
    }
}

struct RetryAfter {
    most: Duration,
}

#[async_trait::async_trait]
impl Middleware for RetryAfter {
    async fn handle(
        &self,
        request: Request,
        extensions: &mut Extensions,
        next: Next<'_>,
    ) -> reqwest_middleware::Result<Response> {
        let response = next.run(request, extensions).await?;
        if matches!(
            response.status(),
            StatusCode::TOO_MANY_REQUESTS | StatusCode::SERVICE_UNAVAILABLE
        ) && let Some(wait) = retry_after(response.headers())
        {
            tracing::info!("{}: asked to wait {wait:?}", response.url());
            tokio::time::sleep(wait.min(self.most)).await;
        }
        Ok(response)
    }
}

/// Either a number of seconds or the date from which to try again.
fn retry_after(headers: &HeaderMap) -> Option<Duration> {
    let value = headers.get(RETRY_AFTER)?.to_str().ok()?;
    match value.parse() {
        Ok(seconds) => Some(Duration::from_secs(seconds)),
        Err(_) => {
            let until = jiff::fmt::rfc2822::parse(value).ok()?.timestamp();
            Duration::try_from(until.duration_since(jiff::Timestamp::now())).ok()
        }
    }
}

impl Client {
    /// `contact` is how crates.io can reach whoever runs this, like an email.
    pub fn new(contact: &str, config: Config) -> Result<Self> {
        let user_agent = format!(
            "criner/{} (+https://github.com/the-lean-crate/criner; contact: {})",
            env!("CARGO_PKG_VERSION"),
            contact
        );
        let retries = ExponentialBackoff::builder()
            .retry_bounds(*config.retry_delay.start(), *config.retry_delay.end())
            .base(config.backoff_base)
            .build_with_max_retries(config.retries);
        Ok(Client {
            client: ClientBuilder::new(
                reqwest::Client::builder()
                    .user_agent(user_agent)
                    .gzip(true)
                    .connect_timeout(config.connect_timeout)
                    .read_timeout(config.chunk_read_timeout)
                    .build()?,
            )
            .with(RetryTransientMiddleware::new_with_policy(retries))
            .with(LogAttempts)
            .with(RetryAfter {
                most: config.max_retry_after,
            })
            .build(),
            base_url: config.base_url,
            retries: config.retries,
        })
    }

    /// `None` if crates.io has no file for this version, which it has not for some it removed.
    pub async fn crate_file(&self, name: &str, version: &str) -> Result<Option<Vec<u8>>> {
        let response = self.get(&format!("crates/{name}/{name}-{version}.crate")).await?;
        if response.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        Ok(Some(response.error_for_status()?.bytes().await?.to_vec()))
    }

    /// A download that breaks off partway continues from the byte it reached, up to `retries` times.
    pub async fn db_dump(&self, url: &Url, mut to: impl AsyncWrite + Unpin) -> Result<()> {
        tracing::info!("downloading {url}");
        let (mut written, mut etag, mut resumes) = (0_u64, None, 0);
        loop {
            let mut request = self.client.get(url.clone());
            if written > 0 {
                request = request.header(RANGE, format!("bytes={written}-"));
                if let Some(etag) = &etag {
                    request = request.header(IF_RANGE, etag);
                }
            }
            let mut response = request.send().await?.error_for_status()?;
            if written > 0 && response.status() != StatusCode::PARTIAL_CONTENT {
                return Err(Error::Message(format!(
                    "cannot continue the db-dump from byte {written}, the server answered {}",
                    response.status()
                )));
            }
            etag = etag.or_else(|| response.headers().get(ETAG).cloned());
            loop {
                match response.chunk().await {
                    Ok(Some(chunk)) => {
                        to.write_all(&chunk).await?;
                        written += chunk.len() as u64;
                        tracing::trace!("{url}: {} bytes more, {written} in total", chunk.len());
                    }
                    Ok(None) => return Ok(()),
                    Err(err) if resumes == self.retries => return Err(err.into()),
                    Err(err) => {
                        tracing::warn!("{url}: broke off after {written} bytes: {err}, continuing from there");
                        break;
                    }
                }
            }
            resumes += 1;
        }
    }

    fn url(&self, path: &str) -> Result<Url> {
        self.base_url.join(path).map_err(|_| Error::Path(path.to_owned()))
    }

    async fn get(&self, path: &str) -> Result<reqwest::Response> {
        Ok(self.client.get(self.url(path)?).send().await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;
    use wiremock::matchers::{header_regex, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    const RETRIES: u32 = 3;
    const MOST_ALLOWED_TO_WAIT: Duration = Duration::from_millis(200);

    async fn mock_client() -> (MockServer, Client) {
        let server = MockServer::start().await;
        let millisecond = Duration::from_millis(1);
        let config = Config {
            base_url: server.uri().parse().unwrap(),
            connect_timeout: millisecond * 50,
            chunk_read_timeout: millisecond * 50,
            retries: RETRIES,
            retry_delay: millisecond..=millisecond,
            max_retry_after: MOST_ALLOWED_TO_WAIT,
            ..Config::default()
        };
        (server, Client::new("me@example.com", config).unwrap())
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
        let (server, client) = mock_client().await;
        Mock::given(path("/crates/foo/foo-1.0.0.crate"))
            .and(header_regex("user-agent", r"^criner/.* contact: me@example\.com\)$"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes("the crate"))
            .expect(1)
            .mount(&server)
            .await;

        assert_eq!(client.crate_file("foo", "1.0.0").await.unwrap().unwrap(), b"the crate");
    }

    #[tokio::test]
    async fn the_db_dump_is_written_out() {
        let (server, client) = mock_client().await;
        answer(&server, ResponseTemplate::new(200).set_body_bytes("the dump"), 1).await;

        let mut written = Vec::new();
        client
            .db_dump(&dump_url(&server.uri().parse().unwrap()), &mut written)
            .await
            .unwrap();
        assert_eq!(written, b"the dump");
    }

    #[tokio::test]
    async fn a_rate_limit_is_waited_out() {
        let (server, client) = mock_client().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(429))
            .up_to_n_times(2)
            .with_priority(1)
            .expect(2)
            .mount(&server)
            .await;
        answer(&server, ResponseTemplate::new(200).set_body_bytes("the crate"), 1).await;

        assert_eq!(client.crate_file("foo", "1.0.0").await.unwrap().unwrap(), b"the crate");
    }

    #[rstest]
    #[case::failing(ResponseTemplate::new(503), RETRIES as u64 + 1)]
    #[case::stalling(ResponseTemplate::new(200).set_delay(Duration::from_secs(5)), RETRIES as u64 + 1)]
    #[tokio::test]
    async fn a_failed_request_is_retried_only_when_it_may_pass(#[case] response: ResponseTemplate, #[case] calls: u64) {
        let (server, client) = mock_client().await;
        answer(&server, response, calls).await;

        assert!(client.crate_file("foo", "1.0.0").await.is_err());
    }

    #[tokio::test]
    async fn a_crate_file_crates_io_does_not_have_is_none_and_asked_for_once() {
        let (server, client) = mock_client().await;
        answer(&server, ResponseTemplate::new(404), 1).await;

        assert_eq!(client.crate_file("foo", "1.0.0").await.unwrap(), None);
    }

    /// Serves the dump cut off after "the ", then answers the request to continue with `second`.
    /// Returns where it listens and the second request as received.
    async fn serve_a_cut_dump(second: &'static str) -> (Url, tokio::task::JoinHandle<String>) {
        use tokio::io::AsyncReadExt;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap()).parse().unwrap();
        let task = tokio::spawn(async move {
            let mut buf = [0; 2048];
            let (mut first, _) = listener.accept().await.unwrap();
            let _request = first.read(&mut buf).await.unwrap();
            first
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 8\r\nETag: \"v1\"\r\n\r\nthe ")
                .await
                .unwrap();
            drop(first);
            let (mut next, _) = listener.accept().await.unwrap();
            let read = next.read(&mut buf).await.unwrap();
            next.write_all(second.as_bytes()).await.unwrap();
            String::from_utf8_lossy(&buf[..read]).to_lowercase()
        });
        (url, task)
    }

    fn dump_url(base: &Url) -> Url {
        base.join("db-dump.tar.gz").unwrap()
    }

    async fn mock_client_at(base_url: Url) -> Client {
        let millisecond = Duration::from_millis(1);
        let config = Config {
            base_url,
            retry_delay: millisecond..=millisecond,
            ..Config::default()
        };
        Client::new("me@example.com", config).unwrap()
    }

    #[tokio::test]
    async fn a_db_dump_that_breaks_off_continues_where_it_stopped() {
        let (url, server) = serve_a_cut_dump("HTTP/1.1 206 Partial Content\r\nContent-Length: 4\r\n\r\ndump").await;
        let mut written = Vec::new();

        mock_client_at(url.clone())
            .await
            .db_dump(&dump_url(&url), &mut written)
            .await
            .unwrap();

        assert_eq!(written, b"the dump");
        let request = server.await.unwrap();
        assert!(request.contains("range: bytes=4-"), "{request}");
        assert!(request.contains("if-range: \"v1\""), "{request}");
    }

    #[tokio::test]
    async fn a_server_that_cannot_continue_is_an_error_and_not_a_garbled_dump() {
        let (url, _server) = serve_a_cut_dump("HTTP/1.1 200 OK\r\nContent-Length: 8\r\n\r\nthe dump").await;

        let result = mock_client_at(url.clone())
            .await
            .db_dump(&dump_url(&url), &mut Vec::new())
            .await;

        assert!(result.is_err());
    }

    #[rstest]
    #[case::seconds("7", Some(Duration::from_secs(7)))]
    #[case::nonsense("soon", None)]
    #[case::a_date_that_passed("Wed, 21 Oct 2015 07:28:00 GMT", None)]
    fn the_wait_is_read_from_retry_after(#[case] value: &str, #[case] expected: Option<Duration>) {
        let headers = HeaderMap::from_iter([(RETRY_AFTER, value.parse().unwrap())]);
        assert_eq!(retry_after(&headers), expected);
    }

    #[test]
    fn a_date_to_try_again_from_is_a_wait_until_then() {
        let in_a_minute = jiff::Timestamp::now() + jiff::SignedDuration::from_secs(60);
        let in_a_minute = jiff::fmt::rfc2822::DateTimePrinter::new()
            .timestamp_to_rfc9110_string(&in_a_minute)
            .unwrap();
        let headers = HeaderMap::from_iter([(RETRY_AFTER, in_a_minute.parse().unwrap())]);
        let wait = retry_after(&headers).unwrap();
        assert!(
            wait > Duration::from_secs(58) && wait <= Duration::from_secs(60),
            "{wait:?}"
        );
    }

    #[tokio::test]
    async fn a_rate_limit_that_says_how_long_to_wait_is_obeyed_up_to_the_most_allowed() {
        let (server, client) = mock_client().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(429).insert_header("retry-after", "3600"))
            .up_to_n_times(1)
            .with_priority(1)
            .mount(&server)
            .await;
        answer(&server, ResponseTemplate::new(200).set_body_bytes("the crate"), 1).await;

        let start = std::time::Instant::now();
        client.crate_file("foo", "1.0.0").await.unwrap();

        assert!(start.elapsed() >= MOST_ALLOWED_TO_WAIT, "{:?}", start.elapsed());
    }
}
