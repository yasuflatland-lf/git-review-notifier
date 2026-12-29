use async_trait::async_trait;
use grn_domain::open_target::OpenTarget;

#[async_trait]
pub trait Browser: Send + Sync {
    async fn open(&self, target: &OpenTarget);
}
