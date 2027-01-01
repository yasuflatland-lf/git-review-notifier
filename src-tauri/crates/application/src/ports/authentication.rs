use crate::credentials::{
    Credentials, DeviceLogin, LoginPoll, ScopeDetails, SecretToken, TokenOwner,
};
use async_trait::async_trait;
use pr_nudger_domain::{identity::Host, settings::AccessScope};
use thiserror::Error;

#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum StartLoginError {
    #[error("device login not configured")]
    NotConfigured,
    #[error("network offline")]
    Offline,
    #[error("authentication unavailable")]
    Unavailable,
}

#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum PollLoginError {
    #[error("device login not configured")]
    NotConfigured,
    #[error("login expired")]
    Expired,
    #[error("access denied")]
    Denied,
    #[error("network offline")]
    Offline,
    #[error("authentication unavailable")]
    Unavailable,
}

#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum CheckTokenError {
    #[error("login revoked")]
    Revoked,
    #[error("network offline")]
    Offline,
    #[error("authentication unavailable")]
    Unavailable,
}

#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum RenewError {
    #[error("device login not configured")]
    NotConfigured,
    #[error("login expired")]
    Expired,
    #[error("access denied")]
    Denied,
    #[error("network offline")]
    Offline,
    #[error("authentication unavailable")]
    Unavailable,
}

#[async_trait]
pub trait Authentication: Send + Sync {
    async fn scope_details(&self, host: &Host, scope: AccessScope) -> ScopeDetails;

    async fn start_device_login(
        &self,
        host: &Host,
        scope: AccessScope,
    ) -> Result<DeviceLogin, StartLoginError>;
    async fn poll_device_login(&self, login: &DeviceLogin) -> Result<LoginPoll, PollLoginError>;
    async fn check_token(
        &self,
        host: &Host,
        token: &SecretToken,
    ) -> Result<TokenOwner, CheckTokenError>;
    async fn renew(
        &self,
        host: &Host,
        credentials: &Credentials,
    ) -> Result<Credentials, RenewError>;
}
