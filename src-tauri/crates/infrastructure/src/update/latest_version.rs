use crate::http_failure::{HttpFailure, classify};
use async_trait::async_trait;
use grn_application::{errors::UpdateCheckError, ports::LatestVersionSource};
use grn_domain::update::AppVersion;
use reqwest::{Client, StatusCode, header};
use serde_json::Value;
use std::time::Duration;

const ENDPOINT: &str = "https://yasuflatland-lf.github.io/git-review-notifier/latest.json";
const MAX_BODY_BYTES: usize = 1024;

pub struct SiteLatestVersion {
    http: Client,
    #[cfg(test)]
    endpoint: Option<String>,
}

impl SiteLatestVersion {
    /// The shared client must have redirects and retries disabled.
    pub fn new(http: Client) -> Self {
        Self {
            http,
            #[cfg(test)]
            endpoint: None,
        }
    }

    #[cfg(test)]
    fn with_endpoint(http: Client, endpoint: String) -> Self {
        Self {
            http,
            endpoint: Some(endpoint),
        }
    }
}

fn request_error(error: reqwest::Error) -> UpdateCheckError {
    match classify(&error) {
        HttpFailure::Offline => UpdateCheckError::Offline,
        HttpFailure::Unavailable => UpdateCheckError::Unavailable,
    }
}

#[async_trait]
impl LatestVersionSource for SiteLatestVersion {
    async fn latest(&self) -> Result<AppVersion, UpdateCheckError> {
        let endpoint = ENDPOINT;
        #[cfg(test)]
        let endpoint = self.endpoint.as_deref().unwrap_or(endpoint);
        let mut response = self
            .http
            .get(endpoint)
            .header(header::USER_AGENT, "git-review-notifier")
            .timeout(Duration::from_secs(10))
            .send()
            .await
            .map_err(request_error)?;
        if response.status() != StatusCode::OK {
            return Err(UpdateCheckError::Unavailable);
        }

        let mut body = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(request_error)? {
            if body.len() + chunk.len() > MAX_BODY_BYTES {
                return Err(UpdateCheckError::Invalid);
            }
            body.extend_from_slice(&chunk);
        }

        let data: Value = serde_json::from_slice(&body).map_err(|_| UpdateCheckError::Invalid)?;
        if data["format"].as_u64() != Some(1) {
            return Err(UpdateCheckError::Invalid);
        }
        let version = data["version"].as_str().ok_or(UpdateCheckError::Invalid)?;
        AppVersion::parse(version).map_err(|_| UpdateCheckError::Invalid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    use std::net::{TcpListener, TcpStream};
    use tokio::time::{Instant, timeout};
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

    const VALID: &str = r#"{"format":1,"version":"0.3.0"}"#;

    fn source(endpoint: String) -> SiteLatestVersion {
        let http = Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .build()
            .unwrap();
        SiteLatestVersion::with_endpoint(http, endpoint)
    }

    async fn check(response: ResponseTemplate) -> Result<AppVersion, UpdateCheckError> {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(response)
            .expect(1)
            .mount(&server)
            .await;
        source(server.uri()).latest().await
    }

    async fn read(body: &str) -> Result<AppVersion, UpdateCheckError> {
        check(ResponseTemplate::new(200).set_body_string(body)).await
    }

    #[tokio::test]
    async fn sends_one_get_without_credentials_or_query() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200).set_body_string(VALID))
            .mount(&server)
            .await;
        source(server.uri()).latest().await.unwrap();

        let requests = server.received_requests().await.unwrap();
        assert_eq!(requests.len(), 1);
        let request = &requests[0];
        assert_eq!(request.headers[header::USER_AGENT], "git-review-notifier");
        assert!(!request.headers.contains_key(header::AUTHORIZATION));
        assert!(!request.headers.contains_key(header::COOKIE));
        assert!(request.url.query().is_none());
    }

    #[tokio::test]
    async fn reads_the_latest_version() {
        assert_eq!(read(VALID).await, Ok(AppVersion::parse("0.3.0").unwrap()));
    }

    #[tokio::test]
    async fn ignores_extra_keys() {
        let body = r#"{"format":1,"version":"1.2.3","extra":{"key":true}}"#;
        assert_eq!(read(body).await, Ok(AppVersion::parse("1.2.3").unwrap()));
    }

    #[tokio::test]
    async fn requires_integer_format_one() {
        for body in [
            r#"{"version":"0.3.0"}"#,
            r#"{"format":"1","version":"0.3.0"}"#,
            r#"{"format":1.0,"version":"0.3.0"}"#,
            r#"{"format":2,"version":"0.3.0"}"#,
        ] {
            assert_eq!(read(body).await, Err(UpdateCheckError::Invalid), "{body}");
        }
    }

    #[tokio::test]
    async fn requires_a_valid_version_string() {
        for body in [
            r#"{"format":1}"#,
            r#"{"format":1,"version":3}"#,
            r#"{"format":1,"version":"v0.3.0"}"#,
        ] {
            assert_eq!(read(body).await, Err(UpdateCheckError::Invalid), "{body}");
        }
    }

    #[tokio::test]
    async fn rejects_invalid_json() {
        assert_eq!(read("not JSON").await, Err(UpdateCheckError::Invalid));
    }

    #[tokio::test]
    async fn accepts_exactly_1024_bytes() {
        let body = format!("{VALID:1024}");
        assert_eq!(read(&body).await, Ok(AppVersion::parse("0.3.0").unwrap()));
    }

    #[tokio::test]
    async fn rejects_1025_bytes_even_for_valid_json() {
        let body = format!("{VALID:1025}");
        assert_eq!(read(&body).await, Err(UpdateCheckError::Invalid));
    }

    #[tokio::test]
    async fn other_statuses_are_unavailable() {
        for status in [201, 404, 500] {
            let response = ResponseTemplate::new(status).set_body_string(VALID);
            assert_eq!(check(response).await, Err(UpdateCheckError::Unavailable));
        }
    }

    #[tokio::test]
    async fn redirects_are_unavailable_and_never_followed() {
        let response = ResponseTemplate::new(302).insert_header("Location", "/other");
        assert_eq!(check(response).await, Err(UpdateCheckError::Unavailable));
    }

    #[tokio::test(start_paused = true)]
    async fn request_times_out_after_ten_seconds() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let site = source(format!("http://{addr}"));
        let start = Instant::now();
        let result = timeout(Duration::from_secs(20), site.latest()).await;

        assert_eq!(result.unwrap(), Err(UpdateCheckError::Unavailable));
        assert!((Duration::from_secs(10)..Duration::from_secs(11)).contains(&start.elapsed()));
    }

    fn accept_request(listener: TcpListener) -> TcpStream {
        let (stream, _) = listener.accept().unwrap();
        for line in BufReader::new(&stream).lines() {
            if line.unwrap().is_empty() {
                break;
            }
        }
        stream
    }

    #[tokio::test]
    async fn stops_reading_as_soon_as_the_body_exceeds_1024_bytes() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let (finish, wait) = std::sync::mpsc::channel();
        let server = std::thread::spawn(move || {
            let mut stream = accept_request(listener);
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: 65536\r\n\r\n{VALID:1025}"
            )
            .unwrap();
            stream.flush().unwrap();
            wait.recv().unwrap();
        });

        let site = source(format!("http://{addr}"));
        let result = timeout(Duration::from_secs(5), site.latest()).await;
        let _ = finish.send(());
        server.join().unwrap();
        assert_eq!(result.unwrap(), Err(UpdateCheckError::Invalid));
    }

    #[tokio::test]
    async fn truncated_response_body_is_unavailable() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let mut stream = accept_request(listener);
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\n{VALID}"
            )
            .unwrap();
            stream.shutdown(std::net::Shutdown::Write).unwrap();
        });

        let result = source(format!("http://{addr}")).latest().await;
        server.join().unwrap();
        assert_eq!(result, Err(UpdateCheckError::Unavailable));
    }

    #[tokio::test]
    async fn connection_refused_is_offline() {
        let addr = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap();
        let result = source(format!("http://{addr}")).latest().await;
        assert_eq!(result, Err(UpdateCheckError::Offline));
    }
}
