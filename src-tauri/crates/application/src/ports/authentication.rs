use crate::{
    credentials::{Credentials, DeviceLogin, LoginPoll, SecretToken, TokenOwner},
    errors::AuthError,
};
use async_trait::async_trait;
use grn_domain::{identity::Host, settings::AccessScope};

#[async_trait]
pub trait Authentication: Send + Sync {
    async fn start_device_login(
        &self,
        host: &Host,
        scope: AccessScope,
    ) -> Result<DeviceLogin, AuthError>;
    async fn poll_device_login(&self, login: &DeviceLogin) -> Result<LoginPoll, AuthError>;
    async fn check_token(&self, host: &Host, token: &SecretToken) -> Result<TokenOwner, AuthError>;
    async fn renew(&self, host: &Host, credentials: &Credentials)
    -> Result<Credentials, AuthError>;
}
