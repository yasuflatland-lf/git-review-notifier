use pr_nudger_application::{
    locale,
    ports::{Clock, Ports},
    restore::restore,
};
use pr_nudger_desktop::{
    browser::SystemBrowser,
    login_item::OsLoginItem,
    notifier::OsNotifier,
    panel_shortcut::GlobalPanelShortcut,
    tray::{TauriTray, initial_image},
};
use pr_nudger_domain::{language::Locale, update::AppVersion};
use pr_nudger_infrastructure::{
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
use pr_nudger_presentation::{state::AppState, sync_loop};
use pr_nudger_shell::{
    actions::{self, ShellActions},
    ipc::screen_events::TauriScreenEvents,
    localized_tray::LocalizedTray,
    text::ShellText,
};
use std::{sync::Arc, time::Duration};
use tauri::{Manager, async_runtime};
use tokio::sync::mpsc;

#[derive(Clone)]
struct CatalogText(Arc<Messages>);

impl ShellText for CatalogText {
    fn text(&self, locale: &Locale, key: &str) -> String {
        self.0.text(locale, key, &[])
    }
}

pub(crate) fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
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
    let client_id = option_env!("PR_NUDGER_OAUTH_CLIENT_ID")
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
        tray: Arc::new(TauriTray::new(
            app.clone(),
            pr_nudger_shell::tray::TRAY_ID,
            messages.clone(),
            os,
        )),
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
    let text = CatalogText(messages);
    ports.tray = Arc::new(LocalizedTray::new(
        app.clone(),
        Arc::new(text.clone()),
        ports.tray,
        locale.clone(),
    ));
    let (state, runs) = AppState::new(ports, session, &locale);
    app.manage(state.clone());
    app.manage(Arc::new(actions::Actions {
        app: app.clone(),
        state: state.clone(),
    }) as Arc<dyn ShellActions>);
    pr_nudger_shell::install(app, initial_image(os)?, &text, &locale)?;
    actions::listen(app.clone(), state.clone(), clicked, pressed);
    async_runtime::spawn(async move {
        state.startup(saved).await;
        sync_loop::run(state, runs).await;
    });
    Ok(())
}
