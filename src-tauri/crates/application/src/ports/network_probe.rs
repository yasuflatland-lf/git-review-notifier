#[async_trait::async_trait]
pub trait NetworkProbe: Send + Sync {
    /// Whether the computer has a usable IPv4 or IPv6 route. Sends nothing.
    async fn has_route(&self) -> bool;
}
