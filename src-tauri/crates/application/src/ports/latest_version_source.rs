use crate::errors::UpdateCheckError;
use async_trait::async_trait;
use grn_domain::update::AppVersion;

#[async_trait]
pub trait LatestVersionSource: Send + Sync {
    async fn latest(&self) -> Result<AppVersion, UpdateCheckError>;
}
