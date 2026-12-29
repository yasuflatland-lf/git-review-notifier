use crate::{credentials::Credentials, errors::StoreError};
use async_trait::async_trait;
use grn_domain::identity::Account;

#[async_trait]
pub trait CredentialStore: Send + Sync {
    async fn save(&self, account: &Account, credentials: &Credentials) -> Result<(), StoreError>;
    async fn load(&self, account: &Account) -> Result<Option<Credentials>, StoreError>;
    async fn delete(&self, account: &Account) -> Result<(), StoreError>;
}
