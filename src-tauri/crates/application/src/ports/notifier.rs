use async_trait::async_trait;
use pr_nudger_domain::{language::Locale, notification::Notification};

#[async_trait]
pub trait Notifier: Send + Sync {
    async fn send(&self, notification: &Notification, locale: &Locale);
}
