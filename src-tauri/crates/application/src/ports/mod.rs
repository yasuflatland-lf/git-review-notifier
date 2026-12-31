use std::sync::Arc;

mod authentication;
mod browser;
mod clock;
mod credential_store;
mod latest_version_source;
mod login_item;
mod network_probe;
mod notifier;
mod panel_shortcut;
mod pull_request_source;
mod screen_events;
mod settings_store;
mod snapshot_store;
mod system_languages;
mod tray;
mod update_store;

pub use authentication::{
    Authentication, CheckTokenError, PollLoginError, RenewError, StartLoginError,
};
pub use browser::Browser;
pub use clock::Clock;
pub use credential_store::CredentialStore;
pub use latest_version_source::LatestVersionSource;
pub use login_item::LoginItem;
pub use network_probe::NetworkProbe;
pub use notifier::Notifier;
pub use panel_shortcut::PanelShortcut;
pub use pull_request_source::PullRequestSource;
pub use screen_events::ScreenEvents;
pub use settings_store::SettingsStore;
pub use snapshot_store::SnapshotStore;
pub use system_languages::SystemLanguages;
pub use tray::Tray;
pub use update_store::UpdateStore;

#[derive(Clone)]
pub struct Ports {
    pub latest_version_source: Arc<dyn LatestVersionSource>,
    pub update_store: Arc<dyn UpdateStore>,
    pub pull_request_source: Arc<dyn PullRequestSource>,
    pub authentication: Arc<dyn Authentication>,
    pub credential_store: Arc<dyn CredentialStore>,
    pub snapshot_store: Arc<dyn SnapshotStore>,
    pub settings_store: Arc<dyn SettingsStore>,
    pub notifier: Arc<dyn Notifier>,
    pub tray: Arc<dyn Tray>,
    pub screen_events: Arc<dyn ScreenEvents>,
    pub browser: Arc<dyn Browser>,
    pub system_languages: Arc<dyn SystemLanguages>,
    pub login_item: Arc<dyn LoginItem>,
    pub panel_shortcut: Arc<dyn PanelShortcut>,
    pub clock: Arc<dyn Clock>,
    pub network_probe: Arc<dyn NetworkProbe>,
}
