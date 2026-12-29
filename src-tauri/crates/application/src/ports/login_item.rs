use crate::errors::SystemError;
use async_trait::async_trait;

#[async_trait]
pub trait LoginItem: Send + Sync {
    async fn set_enabled(&self, enabled: bool) -> Result<(), SystemError>;
}
