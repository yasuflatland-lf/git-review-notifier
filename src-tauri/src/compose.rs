use crate::{ipc::screen_events::TauriScreenEvents, shell::ShellActions, shell_actions, tray};
use grn_application::{
    locale,
    ports::{Clock, Ports, Tray},
    restore::restore,
    view_state::TrayState,
};
use grn_desktop::{
    browser::SystemBrowser, login_item::OsLoginItem, notifier::OsNotifier,
    panel_shortcut::GlobalPanelShortcut, tray::TauriTray,
};
use grn_domain::{language::Locale, update::AppVersion};
use grn_infrastructure::{
    auth::GitHubAuth,
    clock::SystemClock,
    credential_store::KeyringCredentialStore,
    github::GitHubSource,
    messages::Messages,
    network_probe::RouteProbe,
    os::Os,
    settings_store::FileSettingsStore,
    snapshot_store::FileSnapshotStore,
    system_languages::OsLanguages,
    update::{FileUpdateStore, SiteLatestVersion},
};
use grn_presentation::{state::AppState, sync_loop};
use std::{sync::Arc, time::Duration};
use tauri::{AppHandle, Manager, async_runtime};
use tokio::sync::{Mutex, mpsc};

struct LocalizedTray {
    app: AppHandle,
    messages: Arc<Messages>,
    tray: Arc<dyn Tray>,
    locale: Mutex<Locale>,
}

#[async_trait::async_trait]
impl Tray for LocalizedTray {
    async fn show(&self, state: &TrayState, locale: &Locale) {
        self.tray.show(state, locale).await;
        let mut last = self.locale.lock().await;
        if *last != *locale {
            match tray::locale_changed(&self.app, &self.messages, locale).await {
                Ok(()) => *last = locale.clone(),
                Err(error) => tracing::warn!(%error, "Could not update tray language"),
            }
        }
    }
}

pub fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(target_os = "macos")]
    app.set_activation_policy(tauri::ActivationPolicy::Accessory);
    let app = app.handle();
    let os = Os::current();
    let messages = Arc::new(Messages::load());
    let shipped = messages.shipped();
    let (clicks, clicked) = mpsc::channel(32);
    let (presses, pressed) = mpsc::channel(32);
    let http = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .retry(reqwest::retry::never())
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(30))
        .build()?;
    let client_id = option_env!("GRN_OAUTH_CLIENT_ID")
        .filter(|s| !s.is_empty())
        .map(String::from);
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let mut ports = Ports {
        latest_version_source: Arc::new(SiteLatestVersion::new(http.clone())),
        update_store: Arc::new(FileUpdateStore::new(app.path().app_data_dir()?)),
        pull_request_source: Arc::new(GitHubSource::new(http.clone(), clock.clone())),
        authentication: Arc::new(GitHubAuth::new(http, client_id, clock.clone())),
        credential_store: Arc::new(KeyringCredentialStore),
        snapshot_store: Arc::new(FileSnapshotStore::new(app.path().app_data_dir()?)),
        settings_store: Arc::new(FileSettingsStore::new(
            app.path().app_config_dir()?,
            shipped.clone(),
        )),
        notifier: Arc::new(OsNotifier::new(app.clone(), messages.clone(), clicks, os)),
        tray: Arc::new(TauriTray::new(app.clone(), messages.clone(), os)),
        screen_events: Arc::new(TauriScreenEvents::new(app.clone())),
        browser: Arc::new(SystemBrowser::new(app.clone())),
        system_languages: Arc::new(OsLanguages),
        login_item: Arc::new(OsLoginItem::new(app.clone())),
        panel_shortcut: Arc::new(GlobalPanelShortcut::new(app.clone(), presses, os)),
        clock: clock.clone(),
        network_probe: Arc::new(RouteProbe),
    };
    let (mut session, saved) = async_runtime::block_on(restore(&ports, shipped));
    session.set_running_version(AppVersion::parse(env!("CARGO_PKG_VERSION")).ok());
    if session.running_version().is_none() {
        tracing::warn!(
            version = env!("CARGO_PKG_VERSION"),
            "Update check is off for this build"
        );
    }
    let locale = async_runtime::block_on(locale::current_locale(&ports, &session));
    ports.tray = Arc::new(LocalizedTray {
        app: app.clone(),
        messages: messages.clone(),
        tray: ports.tray,
        locale: Mutex::new(locale.clone()),
    });
    let (state, runs) = AppState::new(ports, session, &locale);
    app.manage(state.clone());
    app.manage(Arc::new(shell_actions::Actions {
        app: app.clone(),
        state: state.clone(),
    }) as Arc<dyn ShellActions>);
    tray::install(app, &messages, &locale, os)?;
    shell_actions::listen(app.clone(), state.clone(), clicked, pressed);
    async_runtime::spawn(async move {
        state.startup(saved).await;
        sync_loop::run(state, runs).await;
    });
    Ok(())
}
