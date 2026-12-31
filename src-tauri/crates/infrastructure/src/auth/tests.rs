use super::*;
use AccessScope::{PrivateIncluded, PublicOnly};
use grn_application::testing::FixedClock;
use proptest::{collection::vec, option, prelude::*, sample::select};
use serde_json::{Value, json};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_string, header, method, path},
};

fn now() -> Timestamp {
    Timestamp::new(1_800_000_000_000)
}

fn host() -> Host {
    Host::new("github.com").unwrap()
}

fn secret(value: &str) -> SecretToken {
    SecretToken::new(value.into())
}

fn login() -> DeviceLogin {
    DeviceLogin {
        device_code: secret("device"),
        user_code: "WDJB-MJHT".into(),
        verification: OpenTarget::new("https://github.com/login/device", &host()).unwrap(),
        expires_at: Timestamp::new(now().millis() + 900_000),
        interval: Duration::from_secs(5),
    }
}

fn credentials() -> Credentials {
    Credentials {
        access_token: secret("old"),
        refresh_token: Some(secret("refresh")),
        expires_at: None,
        scope: PublicOnly,
        method: LoginMethod::DeviceFlow,
    }
}

fn reply(status: u16, body: Value) -> ResponseTemplate {
    ResponseTemplate::new(status).set_body_json(body)
}

fn auth(origin: String) -> GitHubAuth {
    let clock = Arc::new(FixedClock::default());
    clock.set(now());
    let mut auth = GitHubAuth::new(
        Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .build()
            .unwrap(),
        Some("client".into()),
        clock,
    );
    auth.origin = Some(origin);
    auth
}

#[tokio::test]
async fn scope_details_match_the_permissions_table() {
    let auth = auth(String::new());
    for (scope, name, url) in [
        (
            PrivateIncluded,
            "repo",
            "https://github.com/settings/tokens/new?scopes=repo",
        ),
        (
            PublicOnly,
            "public_repo",
            "https://github.com/settings/tokens/new?scopes=public_repo",
        ),
    ] {
        let details = auth.scope_details(&host(), scope).await;
        assert_eq!(details.name, name);
        assert_eq!(details.token_page.as_str(), url);
    }
}

async fn mock(
    endpoint: &str,
    form: Option<&str>,
    response: ResponseTemplate,
) -> (MockServer, GitHubAuth) {
    let server = MockServer::start().await;
    let request = Mock::given(path(endpoint))
        .and(header("user-agent", "git-review-notifier"))
        .and(header("accept", "application/json"));
    let request = match form {
        Some(body) => request
            .and(method("POST"))
            .and(header("content-type", "application/x-www-form-urlencoded"))
            .and(body_string(body)),
        None => request
            .and(method("GET"))
            .and(header("authorization", "Bearer pasted")),
    };
    request
        .respond_with(response)
        .expect(1)
        .mount(&server)
        .await;
    let auth = auth(server.uri());
    (server, auth)
}

async fn once(server: &MockServer) {
    server.verify().await;
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
}

#[test]
fn github_endpoints() {
    let host = host();
    assert_eq!(
        endpoints::device_code(&host),
        "https://github.com/login/device/code"
    );
    assert_eq!(
        endpoints::access_token(&host),
        "https://github.com/login/oauth/access_token"
    );
    assert_eq!(
        endpoints::user_profile(&host),
        "https://api.github.com/user"
    );
}

fn device_codes(verification_uri: &str) -> Value {
    json!({
        "device_code": "device", "user_code": "WDJB-MJHT",
        "verification_uri": verification_uri, "expires_in": 900, "interval": 5
    })
}

async fn start(
    scope: AccessScope,
    name: &str,
    response: ResponseTemplate,
) -> Result<DeviceLogin, StartLoginError> {
    let form = format!("client_id=client&scope={name}");
    let (server, auth) = mock("/login/device/code", Some(&form), response).await;
    let result = auth.start_device_login(&host(), scope).await;
    once(&server).await;
    result
}

#[tokio::test]
async fn starts_login_for_each_scope() {
    for (scope, name) in [(PrivateIncluded, "repo"), (PublicOnly, "public_repo")] {
        let response = reply(200, device_codes("https://github.com/login/device"));
        let result = start(scope, name, response).await.unwrap();
        assert_eq!(result, login());
    }
}

#[test]
fn expiry_rejects_a_clock_before_1970_and_an_overflow() {
    assert!(matches!(expiry(Timestamp::new(-1), 1), Err(Unavailable)));
    assert!(matches!(expiry(now(), u64::MAX), Err(Unavailable)));
}

#[tokio::test]
async fn device_verification_target_on_another_host_is_unavailable() {
    assert_eq!(
        start(
            PublicOnly,
            "public_repo",
            reply(200, device_codes("https://example.org/login/device"))
        )
        .await,
        Err(StartLoginError::Unavailable)
    );
}

#[tokio::test]
async fn failed_device_code_response_is_unavailable() {
    for response in [
        reply(503, device_codes("https://github.com/login/device")),
        reply(200, json!({"error":"device_flow_disabled"})),
    ] {
        assert_eq!(
            start(PublicOnly, "public_repo", response).await,
            Err(StartLoginError::Unavailable)
        );
    }
}

async fn poll(response: ResponseTemplate) -> Result<LoginPoll, PollLoginError> {
    let form = "client_id=client&device_code=device&grant_type=urn%3Aietf%3Aparams%3Aoauth%3Agrant-type%3Adevice_code";
    let (server, auth) = mock("/login/oauth/access_token", Some(form), response).await;
    let result = auth.poll_device_login(&login()).await;
    once(&server).await;
    result
}

#[tokio::test]
async fn poll_reads_oauth_errors_even_on_non_success_status() {
    for (status, code, expected) in [
        (200, "authorization_pending", Ok(LoginPoll::Pending)),
        (200, "slow_down", Ok(LoginPoll::SlowDown)),
        (400, "expired_token", Err(PollLoginError::Expired)),
        (200, "access_denied", Err(PollLoginError::Denied)),
        (
            200,
            "incorrect_device_code",
            Err(PollLoginError::Unavailable),
        ),
    ] {
        let mut body = json!({"error": code, "error_description": "Explanation", "error_uri": "https://docs.github.com/"});
        if code == "slow_down" {
            body["interval"] = json!(10);
        }
        assert_eq!(poll(reply(status, body)).await, expected);
    }
}

fn expiring() -> Value {
    json!({
        "access_token": "new", "token_type": "bearer", "scope": "repo,gist",
        "expires_in": 28800, "refresh_token": "next", "refresh_token_expires_in": 15897600
    })
}

fn assert_expiring(tokens: Credentials, scope: AccessScope) {
    assert_eq!(
        tokens,
        Credentials {
            access_token: secret("new"),
            refresh_token: Some(secret("next")),
            expires_at: Some(Timestamp::new(now().millis() + 28_800_000)),
            scope,
            method: LoginMethod::DeviceFlow,
        }
    );
}

#[tokio::test]
async fn granted_with_and_without_expiry() {
    let LoginPoll::Granted(tokens) = poll(reply(200, expiring())).await.unwrap() else {
        panic!("expected granted");
    };
    assert_expiring(tokens, PrivateIncluded);
    let response =
        json!({"access_token":"new", "token_type":"bearer", "scope":"gist, public_repo"});
    assert_eq!(
        poll(reply(200, response)).await,
        Ok(LoginPoll::Granted(Credentials {
            access_token: secret("new"),
            refresh_token: None,
            ..credentials()
        }))
    );
}

#[tokio::test]
async fn grant_without_repository_access_is_denied() {
    let response = json!({"access_token":"new", "token_type":"bearer", "scope":"repo:status,gist"});
    assert_eq!(
        poll(reply(200, response)).await,
        Err(PollLoginError::Denied)
    );
}

#[tokio::test]
async fn unexpected_status_body_and_overflow_are_unavailable() {
    let mut overflow = expiring();
    overflow["expires_in"] = json!(u64::MAX);
    for response in [
        reply(503, expiring()),
        reply(200, json!({"access_token": "", "scope": "repo"})),
        ResponseTemplate::new(200).set_body_string("invalid"),
        reply(200, overflow),
    ] {
        assert_eq!(poll(response).await, Err(PollLoginError::Unavailable));
    }
}

async fn check(response: ResponseTemplate) -> Result<TokenOwner, CheckTokenError> {
    let (server, mut auth) = mock("/user", None, response).await;
    auth.client_id = None;
    let result = auth.check_token(&host(), &secret("pasted")).await;
    once(&server).await;
    result
}

proptest! {
    #![proptest_config(crate::proptest_config::config(256))]

    #[test]
    fn granted_tokens_become_credentials(
        access in select(&["", "new"]),
        refresh in option::of(select(&["", "next"])),
        expires_in in option::of(prop_oneof![0u64..=100_000, Just(u64::MAX)]),
        scope in option::of((
            vec(select(&["repo", "public_repo", "gist", "repo:status", "", " "]), 0..=3),
            select(&[",", ", "]),
        ).prop_map(|(items, separator)| items.join(separator))),
        previous in option::of((
            select(&[PrivateIncluded, PublicOnly]),
            select(&[LoginMethod::DeviceFlow, LoginMethod::PastedToken]),
        ).prop_map(|(scope, method)| Credentials { scope, method, ..credentials() })),
    ) {
        let now = now();
        let items: Vec<_> = scope.as_deref().unwrap_or_default().split(',').map(str::trim).collect();
        let granted = if items.contains(&"repo") {
            Some(PrivateIncluded)
        } else if items.contains(&"public_repo") {
            Some(PublicOnly)
        } else if items == [""] {
            previous.as_ref().map(|old| old.scope)
        } else {
            None
        };
        let expected = if access.is_empty() || refresh == Some("") {
            Err(PollLoginError::Unavailable)
        } else if let Some(scope) = granted {
            let expiry = expires_in.map(|seconds| {
                i64::try_from(i128::from(now.millis()) + i128::from(seconds) * 1000)
                    .map(Timestamp::new)
            }).transpose();
            expiry.map(|expires_at| Credentials {
                access_token: secret(access),
                refresh_token: refresh.map(secret),
                expires_at,
                scope,
                method: previous.as_ref().map_or(LoginMethod::DeviceFlow, |old| old.method.clone()),
            }).map_err(|_| PollLoginError::Unavailable)
        } else {
            Err(PollLoginError::Denied)
        };
        let tokens = Tokens {
            access_token: access.into(),
            refresh_token: refresh.map(String::from),
            expires_in,
            scope,
        };
        let actual = tokens.into_credentials(previous.as_ref(), now).map_err(PollLoginError::from);
        prop_assert_eq!(actual, expected);
    }

    #[test]
    fn scope_is_read_from_whole_comma_separated_names(
        names in vec(
            (
                select(vec![
                    "repo",
                    "public_repo",
                    "repo:status",
                    "repo_deployment",
                    "public_repo:x",
                    "gist",
                    "user",
                    "",
                ]),
                0usize..=2,
                0usize..=2,
            ),
            0..=6,
        ),
    ) {
        let joined = names
            .iter()
            .map(|&(name, left, right)| format!("{}{name}{}", " ".repeat(left), " ".repeat(right)))
            .collect::<Vec<_>>()
            .join(",");
        let expected = if names.iter().any(|&(name, _, _)| name == "repo") {
            Some(PrivateIncluded)
        } else if names.iter().any(|&(name, _, _)| name == "public_repo") {
            Some(PublicOnly)
        } else {
            None
        };
        prop_assert_eq!(access_scope(&joined), expected);
    }
}

#[tokio::test]
async fn profile_and_pasted_token_scopes() {
    for (header, scope) in [
        (Some("repo, user"), TokenScope::Granted(PrivateIncluded)),
        (
            Some("public_repo, repo"),
            TokenScope::Granted(PrivateIncluded),
        ),
        (Some("gist, public_repo"), TokenScope::Granted(PublicOnly)),
        (Some("repo:status, user"), TokenScope::Missing(PublicOnly)),
        (None, TokenScope::Missing(PublicOnly)),
    ] {
        let avatar = "https://github.com/images/error/octocat_happy.gif";
        let mut response = reply(200, json!({"login":"octocat","avatar_url":avatar}));
        if let Some(value) = header {
            response = response.insert_header("X-OAuth-Scopes", value);
        }
        assert_eq!(
            check(response).await,
            Ok(TokenOwner {
                login: Login::new("octocat").unwrap(),
                avatar_url: avatar.into(),
                scope
            })
        );
    }
}

#[tokio::test]
async fn revoked_pasted_token() {
    assert_eq!(
        check(reply(401, Value::Null)).await,
        Err(CheckTokenError::Revoked)
    );
}

#[tokio::test]
async fn unexpected_profile_status_is_unavailable() {
    for status in [403, 500, 503] {
        let profile = json!({"login":"octocat","avatar_url":"https://github.com/avatar.png"});
        assert_eq!(
            check(reply(status, profile)).await,
            Err(CheckTokenError::Unavailable)
        );
    }
}

async fn renew(response: ResponseTemplate) -> Result<Credentials, RenewError> {
    let (server, auth) = mock(
        "/login/oauth/access_token",
        Some("client_id=client&grant_type=refresh_token&refresh_token=refresh"),
        response,
    )
    .await;
    let result = auth.renew(&host(), &credentials()).await;
    once(&server).await;
    result
}

#[tokio::test]
async fn renewal_rotates_tokens_and_preserves_scope_when_omitted() {
    assert_expiring(
        renew(reply(200, expiring())).await.unwrap(),
        PrivateIncluded,
    );
    let mut body = expiring();
    body.as_object_mut().unwrap().remove("scope");
    assert_expiring(renew(reply(200, body)).await.unwrap(), PublicOnly);
}

#[tokio::test]
async fn renewal_with_an_unrelated_scope_is_denied() {
    let body = r#"{"access_token":"new","token_type":"bearer","scope":"gist","expires_in":28800,"refresh_token":"next","refresh_token_expires_in":15897600}"#;
    let response = ResponseTemplate::new(200).set_body_raw(body, "application/json");
    assert_eq!(renew(response).await, Err(RenewError::Denied));
}

#[tokio::test]
async fn rejected_renewal_is_expired() {
    for code in [
        "bad_refresh_token",
        "incorrect_client_credentials",
        "unsupported_grant_type",
    ] {
        assert_eq!(
            renew(reply(200, json!({"error":code}))).await,
            Err(RenewError::Expired),
            "{code}"
        );
    }
}

#[tokio::test]
async fn unexpected_renewal_response_is_unavailable() {
    for response in [
        ResponseTemplate::new(503).set_body_string("invalid"),
        reply(200, json!({"error":"server_error"})),
    ] {
        assert_eq!(renew(response).await, Err(RenewError::Unavailable));
    }
}

#[tokio::test]
async fn renewal_timeout_is_unavailable() {
    let (_server, mut auth) = mock(
        "/login/oauth/access_token",
        Some("client_id=client&grant_type=refresh_token&refresh_token=refresh"),
        reply(200, expiring()).set_delay(Duration::from_secs(5)),
    )
    .await;
    auth.http = Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .retry(reqwest::retry::never())
        .timeout(Duration::from_millis(200))
        .build()
        .unwrap();
    assert_eq!(
        auth.renew(&host(), &credentials()).await,
        Err(RenewError::Unavailable)
    );
}

#[tokio::test]
async fn cut_renewal_response_is_unavailable() {
    use std::io::{BufRead, BufReader, Read, Write};

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let auth = auth(format!("http://{}", listener.local_addr().unwrap()));
    let server = std::thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        let mut request = BufReader::new(&mut socket);
        let mut content_length = None;
        for line in request.by_ref().lines() {
            let line = line.unwrap();
            if line.is_empty() {
                break;
            }
            if let Some((name, value)) = line.split_once(':')
                && name.eq_ignore_ascii_case("content-length")
            {
                content_length = Some(value.trim().parse::<usize>().unwrap());
            }
        }
        let mut body = vec![0; content_length.unwrap()];
        request.read_exact(&mut body).unwrap();
        socket
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 100\r\n\r\n{")
            .unwrap();
    });
    let result = auth.renew(&host(), &credentials()).await;
    server.join().unwrap();
    assert_eq!(result, Err(RenewError::Unavailable));
}

#[tokio::test]
async fn missing_client_id_or_refresh_token_sends_no_request() {
    let server = MockServer::start().await;
    let mut auth = auth(server.uri());
    let pasted = Credentials {
        refresh_token: None,
        method: LoginMethod::PastedToken,
        ..credentials()
    };
    assert_eq!(auth.renew(&host(), &pasted).await, Err(RenewError::Expired));
    auth.client_id = None;
    assert_eq!(auth.renew(&host(), &pasted).await, Err(RenewError::Expired));
    assert_eq!(
        auth.start_device_login(&host(), PublicOnly).await,
        Err(StartLoginError::NotConfigured)
    );
    assert_eq!(
        auth.poll_device_login(&login()).await,
        Err(PollLoginError::NotConfigured)
    );
    assert_eq!(
        auth.renew(&host(), &credentials()).await,
        Err(RenewError::NotConfigured)
    );
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn connection_failure_is_offline() {
    let auth = auth("http://127.0.0.1:0".into());
    assert_eq!(
        auth.renew(&host(), &credentials()).await,
        Err(RenewError::Offline)
    );
    assert_eq!(
        auth.check_token(&host(), &secret("pasted")).await,
        Err(CheckTokenError::Offline)
    );
}
