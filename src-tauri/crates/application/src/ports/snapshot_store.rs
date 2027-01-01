use crate::errors::StoreError;
use async_trait::async_trait;
use pr_nudger_domain::{identity::Account, tracking::TrackedPullRequests};

#[async_trait]
pub trait SnapshotStore: Send + Sync {
    async fn save(&self, tracked: &TrackedPullRequests) -> Result<(), StoreError>;
    async fn load(&self, account: &Account) -> Result<Option<TrackedPullRequests>, StoreError>;
    async fn delete(&self, account: &Account) -> Result<(), StoreError>;
}
