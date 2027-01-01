mod endpoints;

#[cfg(test)]
mod tests;

use crate::http_failure::{HttpFailure, classify};
use async_trait::async_trait;
use pr_nudger_application::{
    credentials::{
        Credentials, DeviceLogin, LoginMethod, LoginPoll, ScopeDetails, SecretToken, TokenOwner,
        TokenScope,
    },
    ports::{Authentication, CheckTokenError, Clock, PollLoginError, RenewError, StartLoginError},
};
use pr_nudger_domain::{
    identity::{Host, Login},
    open_target::OpenTarget,
    settings::AccessScope,
    time::Timestamp,
};
use reqwest::{Client, RequestBuilder, Response, StatusCode, Url, header};
use serde::{Deserialize, de::DeserializeOwned};
use std::{sync::Arc, time::Duration};

#[derive(Debug)]
struct MissingClientId;

#[derive(Debug)]
struct Unavailable;

#[derive(Debug)]
enum RequestError {
    Offline,
    Unavailable,
}

#[derive(Debug)]
enum CredentialError {
    Denied,
    Unavailable,
}

macro_rules! single_failure {
    ($source:ty => $variant:ident for $($target:ty),+) => {
        $(
            impl From<$source> for $target {
                fn from(_: $source) -> Self {
                    Self::$variant
                }
            }
        )+
    };
}

single_failure!(MissingClientId => NotConfigured for StartLoginError, PollLoginError, RenewError);
single_failure!(Unavailable => Unavailable for RequestError, CredentialError, StartLoginError, CheckTokenError);

macro_rules! shared_errors {
    ($source:ident { $($variant:ident),+ } => $target:ty) => {
        impl From<$source> for $target {
            fn from(error: $source) -> Self {
                match error {
                    $($source::$variant => Self::$variant,)+
                }
            }
        }
    };
}

shared_errors!(RequestError { Offline, Unavailable } => StartLoginError);
shared_errors!(RequestError { Offline, Unavailable } => PollLoginError);
shared_errors!(RequestError { Offline, Unavailable } => CheckTokenError);
shared_errors!(RequestError { Offline, Unavailable } => RenewError);
shared_errors!(CredentialError { Denied, Unavailable } => PollLoginError);
shared_errors!(CredentialError { Denied, Unavailable } => RenewError);

pub struct GitHubAuth {
    http: Client,
    client_id: Option<String>,
    clock: Arc<dyn Clock>,
    #[cfg(test)]
    origin: Option<String>,
}

impl GitHubAuth {
    /// Disable redirects and retries on the client to keep each exchange to one HTTP request.
    pub fn new(http: Client, client_id: Option<String>, clock: Arc<dyn Clock>) -> Self {
        Self {
            http,
            client_id,
            clock,
            #[cfg(test)]
            origin: None,
        }
    }

    fn client_id(&self) -> Result<&str, MissingClientId> {
        self.client_id.as_deref().ok_or(MissingClientId)
    }

    fn endpoint(&self, url: String) -> String {
        #[cfg(test)]
        if let Some(origin) = &self.origin {
            return format!("{origin}{}", Url::parse(&url).unwrap().path());
        }
        url
    }

    async fn post_form(
        &self,
        url: String,
        form: &[(&str, &str)],
    ) -> Result<Response, RequestError> {
        send(self.http.post(self.endpoint(url)).form(form)).await
    }

    async fn exchange(
        &self,
        host: &Host,
        form: &[(&str, &str)],
    ) -> Result<TokenResponse, RequestError> {
        let response = self.post_form(endpoints::access_token(host), form).await?;
        let status = response.status();
        let result = decode(response).await?;
        if status != StatusCode::OK && matches!(result, TokenResponse::Granted(_)) {
            return Err(RequestError::Unavailable);
        }
        Ok(result)
    }
}

async fn send(request: RequestBuilder) -> Result<Response, RequestError> {
    request
        .header(header::USER_AGENT, "pr-nudger")
        .header(header::ACCEPT, "application/json")
        .send()
        .await
        .map_err(|error| match classify(&error) {
            HttpFailure::Offline => RequestError::Offline,
            HttpFailure::Unavailable => RequestError::Unavailable,
        })
}

async fn decode<T: DeserializeOwned>(response: Response) -> Result<T, Unavailable> {
    let bytes = response.bytes().await.map_err(|_| Unavailable)?;
    serde_json::from_slice(&bytes).map_err(|_| Unavailable)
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
    fn into_credentials(
        self,
        previous: Option<&Credentials>,
        now: Timestamp,
    ) -> Result<Credentials, CredentialError> {
        if self.access_token.is_empty() || self.refresh_token.as_ref().is_some_and(String::is_empty)
        {
            return Err(CredentialError::Unavailable);
        }
        let scope = match self.scope.filter(|scopes| !scopes.trim().is_empty()) {
            Some(scopes) => access_scope(&scopes),
            None => previous.map(|old| old.scope),
        }
        .ok_or(CredentialError::Denied)?;
        Ok(Credentials {
            access_token: SecretToken::new(self.access_token),
            refresh_token: self.refresh_token.map(SecretToken::new),
            expires_at: self
                .expires_in
                .map(|seconds| expiry(now, seconds))
                .transpose()?,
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

fn expiry(now: Timestamp, seconds: u64) -> Result<Timestamp, Unavailable> {
    if now.millis() < 0 {
        return Err(Unavailable);
    }
    let seconds = i64::try_from(seconds).map_err(|_| Unavailable)?;
    let delay = seconds.checked_mul(1000).ok_or(Unavailable)?;
    let millis = now.millis().checked_add(delay).ok_or(Unavailable)?;
    Ok(Timestamp::new(millis))
}

fn scope_name(scope: AccessScope) -> &'static str {
    match scope {
        AccessScope::PrivateIncluded => "repo",
        AccessScope::PublicOnly => "public_repo",
    }
}

fn access_scope(scopes: &str) -> Option<AccessScope> {
    AccessScope::CHOICES.into_iter().find(|&scope| {
        scopes
            .split(',')
            .any(|item| item.trim() == scope_name(scope))
    })
}

#[async_trait]
impl Authentication for GitHubAuth {
    async fn scope_details(&self, host: &Host, scope: AccessScope) -> ScopeDetails {
        let name = scope_name(scope);
        ScopeDetails {
            name: name.into(),
            token_page: OpenTarget::new(&endpoints::token_creation(host, name), host)
                .expect("the token page is on the login host"),
        }
    }

    async fn start_device_login(
        &self,
        host: &Host,
        scope: AccessScope,
    ) -> Result<DeviceLogin, StartLoginError> {
        let form = [
            ("client_id", self.client_id()?),
            ("scope", scope_name(scope)),
        ];
        let response = self.post_form(endpoints::device_code(host), &form).await?;
        if response.status() != StatusCode::OK {
            return Err(StartLoginError::Unavailable);
        }
        let codes: DeviceCodes = decode(response).await?;
        if codes.device_code.is_empty() || codes.user_code.is_empty() {
            return Err(StartLoginError::Unavailable);
        }
        Ok(DeviceLogin {
            user_code: codes.user_code,
            verification: OpenTarget::new(&codes.verification_uri, host)
                .map_err(|_| StartLoginError::Unavailable)?,
            expires_at: expiry(self.clock.now(), codes.expires_in)?,
            interval: Duration::from_secs(codes.interval),
            device_code: SecretToken::new(codes.device_code),
        })
    }

    async fn poll_device_login(&self, login: &DeviceLogin) -> Result<LoginPoll, PollLoginError> {
        let form = [
            ("client_id", self.client_id()?),
            ("device_code", login.device_code.expose()),
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
        ];
        let url =
            Url::parse(login.verification.as_str()).map_err(|_| PollLoginError::Unavailable)?;
        let host = Host::new(url.host_str().ok_or(PollLoginError::Unavailable)?)
            .map_err(|_| PollLoginError::Unavailable)?;
        match self.exchange(&host, &form).await? {
            TokenResponse::Granted(tokens) => Ok(LoginPoll::Granted(
                tokens.into_credentials(None, self.clock.now())?,
            )),
            TokenResponse::Error { error } => match error.as_str() {
                "authorization_pending" => Ok(LoginPoll::Pending),
                "slow_down" => Ok(LoginPoll::SlowDown),
                "expired_token" => Err(PollLoginError::Expired),
                "access_denied" => Err(PollLoginError::Denied),
                _ => Err(PollLoginError::Unavailable),
            },
        }
    }

    async fn check_token(
        &self,
        host: &Host,
        token: &SecretToken,
    ) -> Result<TokenOwner, CheckTokenError> {
        let response = send(
            self.http
                .get(self.endpoint(endpoints::user_profile(host)))
                .bearer_auth(token.expose()),
        )
        .await?;
        match response.status() {
            StatusCode::UNAUTHORIZED => return Err(CheckTokenError::Revoked),
            StatusCode::OK => {}
            _ => return Err(CheckTokenError::Unavailable),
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
            login: Login::new(&profile.login).map_err(|_| CheckTokenError::Unavailable)?,
            avatar_url: profile.avatar_url,
            scope,
        })
    }

    async fn renew(
        &self,
        host: &Host,
        credentials: &Credentials,
    ) -> Result<Credentials, RenewError> {
        let refresh_token = credentials
            .refresh_token
            .as_ref()
            .ok_or(RenewError::Expired)?;
        let form = [
            ("client_id", self.client_id()?),
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token.expose()),
        ];
        match self.exchange(host, &form).await? {
            TokenResponse::Granted(tokens) => {
                Ok(tokens.into_credentials(Some(credentials), self.clock.now())?)
            }
            TokenResponse::Error { error }
                if matches!(
                    error.as_str(),
                    "bad_refresh_token" | "incorrect_client_credentials" | "unsupported_grant_type"
                ) =>
            {
                Err(RenewError::Expired)
            }
            TokenResponse::Error { .. } => Err(RenewError::Unavailable),
        }
    }
}
