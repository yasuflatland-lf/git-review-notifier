use crate::{
    ipc::screen_events::TauriScreenEvents, shell::ShellActions, shell_actions, state::AppState,
    sync_loop, tray,
};
use grn_application::{
    errors::StoreError,
    locale,
    ports::{Ports, Tray},
    session::{Session, SignedIn},
    view_state::TrayState,
};
use grn_domain::{
    language::{Locale, ShippedLocales},
    settings::{AccessScope, Settings},
};
use grn_infrastructure::{
    auth::GitHubAuth, browser::SystemBrowser, clock::SystemClock,
    credential_store::KeyringCredentialStore, github::GitHubSource, login_item::OsLoginItem,
    messages::Messages, notifier::OsNotifier, os::Os, panel_shortcut::GlobalPanelShortcut,
    settings_store::FileSettingsStore, snapshot_store::FileSnapshotStore,
    system_languages::OsLanguages, tray::TauriTray,
};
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

fn loaded<T>(item: &str, result: Result<Option<T>, StoreError>) -> Option<T> {
    result.unwrap_or_else(|error| {
        tracing::warn!(%error, item, "Could not restore saved data");
        None
    })
}

pub async fn restore(ports: &Ports, shipped_locales: ShippedLocales) -> (Session, bool) {
    let Some(account) = loaded("account", ports.settings_store.load_current_account().await) else {
        return (Session::new(shipped_locales), false);
    };
    let settings = loaded("settings", ports.settings_store.load(&account).await);
    let saved = settings.is_some();
    let tracked = loaded("snapshot", ports.snapshot_store.load(&account).await);
    let scope = loaded("credentials", ports.credential_store.load(&account).await)
        .map_or(AccessScope::PrivateIncluded, |credentials| {
            credentials.scope
        });
    let settings = settings.unwrap_or_else(|| Settings::default_for(account));
    let mut signed_in = SignedIn::new(settings, tracked, scope, None);
    signed_in.sync_mut().last_success = signed_in
        .tracked()
        .snapshot()
        .map(|snapshot| snapshot.fetched_at());
    (Session::restored(shipped_locales, signed_in), saved)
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
    let mut ports = Ports {
        pull_request_source: Arc::new(GitHubSource::new(http.clone())),
        authentication: Arc::new(GitHubAuth::new(http, client_id)),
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
        clock: Arc::new(SystemClock),
    };
    let (session, saved) = async_runtime::block_on(restore(&ports, shipped));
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
        sync_loop::run(state, runs, sync_loop::has_route).await;
    });
    Ok(())
}

#[cfg(test)]
mod tests;
