use crate::errors::ShortcutError;
use async_trait::async_trait;
use pr_nudger_domain::settings::Shortcut;

#[async_trait]
pub trait PanelShortcut: Send + Sync {
    /// On failure, the adapter restores the previous shortcut so the caller keeps the saved value.
    /// Only if the OS also refuses to restore it does the shortcut remain unregistered.
    async fn register(&self, shortcut: Option<&Shortcut>) -> Result<(), ShortcutError>;
}
