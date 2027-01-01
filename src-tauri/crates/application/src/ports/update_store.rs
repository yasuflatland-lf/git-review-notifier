use crate::errors::StoreError;
use async_trait::async_trait;
use pr_nudger_domain::update::UpdateState;

#[async_trait]
pub trait UpdateStore: Send + Sync {
    async fn save(&self, state: &UpdateState) -> Result<(), StoreError>;
    async fn load(&self) -> Result<Option<UpdateState>, StoreError>;
}
