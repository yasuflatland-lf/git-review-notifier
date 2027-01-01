use crate::errors::StoreError;
use async_trait::async_trait;
use pr_nudger_domain::{identity::Account, settings::Settings};

#[async_trait]
pub trait SettingsStore: Send + Sync {
    async fn save(&self, settings: &Settings) -> Result<(), StoreError>;
    async fn load(&self, account: &Account) -> Result<Option<Settings>, StoreError>;
    async fn save_current_account(&self, account: Option<&Account>) -> Result<(), StoreError>;
    async fn load_current_account(&self) -> Result<Option<Account>, StoreError>;
}
