mod endpoints;

#[cfg(test)]
mod tests;

use crate::http_failure::{HttpFailure, classify};
use async_trait::async_trait;
use grn_application::{
    credentials::{
        Credentials, DeviceLogin, LoginMethod, LoginPoll, SecretToken, TokenOwner, TokenScope,
    },
    errors::AuthError,
    ports::Authentication,
};
use grn_domain::{
    identity::{Host, Login},
    open_target::OpenTarget,
    settings::AccessScope,
    time::Timestamp,
};
use reqwest::{Client, RequestBuilder, Response, StatusCode, Url, header};
use serde::{Deserialize, de::DeserializeOwned};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub struct GitHubAuth {
    http: Client,
    client_id: Option<String>,
    #[cfg(test)]
    origin: Option<String>,
}

impl GitHubAuth {
    /// Disable redirects and retries on the client to keep each exchange to one HTTP request.
    pub fn new(http: Client, client_id: Option<String>) -> Self {
        Self {
            http,
            client_id,
            #[cfg(test)]
            origin: None,
        }
    }

    fn client_id(&self) -> Result<&str, AuthError> {
        self.client_id.as_deref().ok_or(AuthError::NotConfigured)
    }

    fn endpoint(&self, url: String) -> String {
        #[cfg(test)]
        if let Some(origin) = &self.origin {
            return format!("{origin}{}", Url::parse(&url).unwrap().path());
        }
        url
    }

    async fn post_form(&self, url: String, form: &[(&str, &str)]) -> Result<Response, AuthError> {
        send(self.http.post(self.endpoint(url)).form(form)).await
    }

    async fn exchange(
        &self,
        host: &Host,
        form: &[(&str, &str)],
    ) -> Result<TokenResponse, AuthError> {
        let response = self.post_form(endpoints::access_token(host), form).await?;
        let status = response.status();
        let result = decode(response).await?;
        if status != StatusCode::OK && matches!(result, TokenResponse::Granted(_)) {
            return Err(AuthError::Unavailable);
        }
        Ok(result)
    }
}

async fn send(request: RequestBuilder) -> Result<Response, AuthError> {
    request
        .header(header::USER_AGENT, "git-review-notifier")
        .header(header::ACCEPT, "application/json")
        .send()
        .await
        .map_err(|error| match classify(&error) {
            HttpFailure::Offline => AuthError::Offline,
            HttpFailure::Unavailable => AuthError::Unavailable,
        })
}

async fn decode<T: DeserializeOwned>(response: Response) -> Result<T, AuthError> {
    let bytes = response.bytes().await.map_err(|_| AuthError::Unavailable)?;
    serde_json::from_slice(&bytes).map_err(|_| AuthError::Unavailable)
}

#[derive(Deserialize)]
struct DeviceCodes {
    device_code: String,
    user_code: String,
    verification_uri: String,
    expires_in: u64,
    interval: u64,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum TokenResponse {
    Error { error: String },
    Granted(Tokens),
}

#[derive(Deserialize)]
struct Tokens {
    access_token: String,
    refresh_token: Option<String>,
    expires_in: Option<u64>,
    scope: Option<String>,
}

impl Tokens {
    fn into_credentials(self, previous: Option<&Credentials>) -> Result<Credentials, AuthError> {
        if self.access_token.is_empty() || self.refresh_token.as_ref().is_some_and(String::is_empty)
        {
            return Err(AuthError::Unavailable);
        }
        let scope = match self.scope {
            Some(scopes) => access_scope(&scopes),
            None => previous.map(|old| old.scope),
        }
        .ok_or(AuthError::Denied)?;
        Ok(Credentials {
            access_token: SecretToken::new(self.access_token),
            refresh_token: self.refresh_token.map(SecretToken::new),
            expires_at: self.expires_in.map(expiry).transpose()?,
            scope,
            method: previous.map_or(LoginMethod::DeviceFlow, |old| old.method.clone()),
        })
    }
}

#[derive(Deserialize)]
struct Profile {
    login: String,
    avatar_url: String,
}

fn expiry(seconds: u64) -> Result<Timestamp, AuthError> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| AuthError::Unavailable)?;
    let expires = now
        .checked_add(Duration::from_secs(seconds))
        .ok_or(AuthError::Unavailable)?;
    let millis = i64::try_from(expires.as_millis()).map_err(|_| AuthError::Unavailable)?;
    Ok(Timestamp::new(millis))
}

fn scope_name(scope: AccessScope) -> &'static str {
    match scope {
        AccessScope::PrivateIncluded => "repo",
        AccessScope::PublicOnly => "public_repo",
    }
}

fn access_scope(scopes: &str) -> Option<AccessScope> {
    [AccessScope::PrivateIncluded, AccessScope::PublicOnly]
        .into_iter()
        .find(|&scope| {
            scopes
                .split(',')
                .any(|item| item.trim() == scope_name(scope))
        })
}

#[async_trait]
impl Authentication for GitHubAuth {
    async fn start_device_login(
        &self,
        host: &Host,
        scope: AccessScope,
    ) -> Result<DeviceLogin, AuthError> {
        let form = [
            ("client_id", self.client_id()?),
            ("scope", scope_name(scope)),
        ];
        let response = self.post_form(endpoints::device_code(host), &form).await?;
        if response.status() != StatusCode::OK {
            return Err(AuthError::Unavailable);
        }
        let codes: DeviceCodes = decode(response).await?;
        if codes.device_code.is_empty() || codes.user_code.is_empty() {
            return Err(AuthError::Unavailable);
        }
        Ok(DeviceLogin {
            user_code: codes.user_code,
            verification: OpenTarget::new(&codes.verification_uri, host)
                .map_err(|_| AuthError::Unavailable)?,
            expires_at: expiry(codes.expires_in)?,
            interval: Duration::from_secs(codes.interval),
            device_code: SecretToken::new(codes.device_code),
        })
    }

    async fn poll_device_login(&self, login: &DeviceLogin) -> Result<LoginPoll, AuthError> {
        let form = [
            ("client_id", self.client_id()?),
            ("device_code", login.device_code.expose()),
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
        ];
        let url = Url::parse(login.verification.as_str()).map_err(|_| AuthError::Unavailable)?;
        let host = Host::new(url.host_str().ok_or(AuthError::Unavailable)?)
            .map_err(|_| AuthError::Unavailable)?;
        match self.exchange(&host, &form).await? {
            TokenResponse::Granted(tokens) => tokens.into_credentials(None).map(LoginPoll::Granted),
            TokenResponse::Error { error } => match error.as_str() {
                "authorization_pending" => Ok(LoginPoll::Pending),
                "slow_down" => Ok(LoginPoll::SlowDown),
                "expired_token" => Err(AuthError::Expired),
                "access_denied" => Err(AuthError::Denied),
                _ => Err(AuthError::Unavailable),
            },
        }
    }

    async fn check_token(&self, host: &Host, token: &SecretToken) -> Result<TokenOwner, AuthError> {
        let response = send(
            self.http
                .get(self.endpoint(endpoints::user_profile(host)))
                .bearer_auth(token.expose()),
        )
        .await?;
        match response.status() {
            StatusCode::UNAUTHORIZED => return Err(AuthError::Revoked),
            StatusCode::OK => {}
            _ => return Err(AuthError::Unavailable),
        }
        let scope = response
            .headers()
            .get("x-oauth-scopes")
            .and_then(|value| value.to_str().ok())
            .and_then(access_scope)
            .map_or(
                TokenScope::Missing(AccessScope::PublicOnly),
                TokenScope::Granted,
            );
        let profile: Profile = decode(response).await?;
        Ok(TokenOwner {
            login: Login::new(&profile.login).map_err(|_| AuthError::Unavailable)?,
            avatar_url: profile.avatar_url,
            scope,
        })
    }

    async fn renew(
        &self,
        host: &Host,
        credentials: &Credentials,
    ) -> Result<Credentials, AuthError> {
        let refresh_token = credentials
            .refresh_token
            .as_ref()
            .ok_or(AuthError::Expired)?;
        let form = [
            ("client_id", self.client_id()?),
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token.expose()),
        ];
        match self.exchange(host, &form).await? {
            TokenResponse::Granted(tokens) => tokens.into_credentials(Some(credentials)),
            TokenResponse::Error { error }
                if matches!(
                    error.as_str(),
                    "bad_refresh_token" | "incorrect_client_credentials" | "unsupported_grant_type"
                ) =>
            {
                Err(AuthError::Expired)
            }
            TokenResponse::Error { .. } => Err(AuthError::Unavailable),
        }
    }
}
