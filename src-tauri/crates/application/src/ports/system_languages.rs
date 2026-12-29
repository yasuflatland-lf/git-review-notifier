use async_trait::async_trait;

#[async_trait]
pub trait SystemLanguages: Send + Sync {
    async fn preferred(&self) -> Vec<String>;
}
