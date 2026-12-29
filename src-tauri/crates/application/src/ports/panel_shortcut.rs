use crate::errors::ShortcutError;
use async_trait::async_trait;
use grn_domain::settings::Shortcut;

#[async_trait]
pub trait PanelShortcut: Send + Sync {
    async fn register(&self, shortcut: Option<&Shortcut>) -> Result<(), ShortcutError>;
}
