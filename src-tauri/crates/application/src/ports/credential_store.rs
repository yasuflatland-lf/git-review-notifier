use crate::{credentials::Credentials, errors::StoreError};
use async_trait::async_trait;
use pr_nudger_domain::identity::Account;

#[async_trait]
pub trait CredentialStore: Send + Sync {
    async fn save(&self, account: &Account, credentials: &Credentials) -> Result<(), StoreError>;
    async fn load(&self, account: &Account) -> Result<Option<Credentials>, StoreError>;
    async fn delete(&self, account: &Account) -> Result<(), StoreError>;
    /// Saves `credentials` only while the stored ones are still `expected`, with no
    /// save or delete in between. Returns whether it saved.
    async fn replace(
        &self,
        account: &Account,
        expected: &Credentials,
        credentials: &Credentials,
    ) -> Result<bool, StoreError>;
}
