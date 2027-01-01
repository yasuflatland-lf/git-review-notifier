use crate::view_state::TrayState;
use async_trait::async_trait;
use pr_nudger_domain::language::Locale;

#[async_trait]
pub trait Tray: Send + Sync {
    async fn show(&self, state: &TrayState, locale: &Locale);
}
