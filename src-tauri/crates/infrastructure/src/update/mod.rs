mod latest_version;
pub mod store;

pub use latest_version::SiteLatestVersion;
pub use store::FileUpdateStore;

use async_trait::async_trait;
use grn_application::{
    errors::{StoreError, UpdateCheckError},
    ports::{LatestVersionSource, UpdateStore},
};
use grn_domain::update::{AppVersion, UpdateState};

pub struct NoLatestVersion;

#[async_trait]
impl LatestVersionSource for NoLatestVersion {
    async fn latest(&self) -> Result<AppVersion, UpdateCheckError> {
        Err(UpdateCheckError::Unavailable)
    }
}

pub struct NoUpdateStore;

#[async_trait]
impl UpdateStore for NoUpdateStore {
    async fn save(&self, _state: &UpdateState) -> Result<(), StoreError> {
        Ok(())
    }

    async fn load(&self) -> Result<Option<UpdateState>, StoreError> {
        Ok(None)
    }
}
