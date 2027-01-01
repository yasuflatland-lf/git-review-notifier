use super::{Calls, Script};
use crate::{
    credentials::{Credentials, DeviceLogin, LoginPoll, ScopeDetails, SecretToken, TokenOwner},
    errors::SourceError,
    fetched::Fetched,
    ports::{
        Authentication, CheckTokenError, PollLoginError, PullRequestSource, RenewError,
        StartLoginError,
    },
};
use async_trait::async_trait;
use pr_nudger_domain::{
    identity::{Account, Host},
    open_target::OpenTarget,
    pull_request::Snapshot,
    settings::AccessScope,
};

#[derive(Default)]
pub struct FakePullRequestSource {
    pub calls: Calls<(Account, SecretToken, Option<Snapshot>)>,
    pub fetch: Script<Result<Fetched, SourceError>>,
}

#[async_trait]
impl PullRequestSource for FakePullRequestSource {
    async fn fetch(
        &self,
        account: &Account,
        token: &SecretToken,
        previous: Option<&Snapshot>,
    ) -> Result<Fetched, SourceError> {
        self.calls
            .record((account.clone(), token.clone(), previous.cloned()));
        self.fetch
            .next()
            .expect("unscripted PullRequestSource::fetch")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AuthenticationCall {
    StartDeviceLogin(Host, AccessScope),
    PollDeviceLogin(DeviceLogin),
    CheckToken(Host, SecretToken),
    Renew(Host, Credentials),
}

#[derive(Default)]
pub struct FakeAuthentication {
    pub calls: Calls<AuthenticationCall>,
    pub start_device_login: Script<Result<DeviceLogin, StartLoginError>>,
    pub poll_device_login: Script<Result<LoginPoll, PollLoginError>>,
    pub check_token: Script<Result<TokenOwner, CheckTokenError>>,
    pub renew: Script<Result<Credentials, RenewError>>,
}

#[async_trait]
impl Authentication for FakeAuthentication {
    async fn scope_details(&self, host: &Host, scope: AccessScope) -> ScopeDetails {
        let name = match scope {
            AccessScope::PrivateIncluded => "scope-private",
            AccessScope::PublicOnly => "scope-public",
        };
        ScopeDetails {
            name: name.into(),
            token_page: OpenTarget::new(&format!("https://{}/tokens/{name}", host.as_str()), host)
                .unwrap(),
        }
    }

    async fn start_device_login(
        &self,
        host: &Host,
        scope: AccessScope,
    ) -> Result<DeviceLogin, StartLoginError> {
        self.calls
            .record(AuthenticationCall::StartDeviceLogin(host.clone(), scope));
        self.start_device_login
            .next()
            .expect("unscripted Authentication::start_device_login")
    }

    async fn poll_device_login(&self, login: &DeviceLogin) -> Result<LoginPoll, PollLoginError> {
        self.calls
            .record(AuthenticationCall::PollDeviceLogin(login.clone()));
        self.poll_device_login
            .next()
            .expect("unscripted Authentication::poll_device_login")
    }

    async fn check_token(
        &self,
        host: &Host,
        token: &SecretToken,
    ) -> Result<TokenOwner, CheckTokenError> {
        self.calls
            .record(AuthenticationCall::CheckToken(host.clone(), token.clone()));
        self.check_token
            .next()
            .expect("unscripted Authentication::check_token")
    }

    async fn renew(
        &self,
        host: &Host,
        credentials: &Credentials,
    ) -> Result<Credentials, RenewError> {
        self.calls
            .record(AuthenticationCall::Renew(host.clone(), credentials.clone()));
        self.renew.next().expect("unscripted Authentication::renew")
    }
}
