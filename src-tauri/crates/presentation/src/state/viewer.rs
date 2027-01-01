use super::AppState;
use pr_nudger_application::{
    build_display, change_dark_appearance, change_fading, change_language, collapse,
    credentials::PermissionChoice,
    errors::{ShortcutError, SystemError},
    list_repositories::{self, RepositoryEntry},
    locale, login, mute_repository,
    open_target::{self, OpenError},
    panel_seen,
    preview_pattern::{self, PatternPreviewState},
    settings, switch_view,
    update_patterns::{self, SavePatternsError},
    view_state::{PanelState, SettingsState},
};
use pr_nudger_domain::{
    appearance::DarkAppearance,
    fading::Fading,
    grouping::PatternRule,
    identity::{Login, RepositoryName},
    language::LanguagePreference,
    settings::{CollapseKey, Shortcut, View},
};
use std::sync::Arc;

impl AppState {
    pub async fn panel(&self) -> PanelState {
        let session = self.session.lock().await;
        let locale = locale::current_locale(&self.ports, &session).await;
        build_display::panel_state(&session, &locale)
    }

    pub async fn settings_state(&self) -> Option<SettingsState> {
        let session = self.session.lock().await;
        settings::settings_state(&self.ports, &session).await
    }

    pub async fn permission_choices(&self) -> Vec<PermissionChoice> {
        let session = self.session.lock().await;
        login::permission_choices(&self.ports, &session).await
    }

    pub async fn open_target(&self, url: &str) -> Result<(), OpenError> {
        let session = self.session.lock().await;
        open_target::open_target(&self.ports, &session, url).await
    }

    pub async fn repositories(&self, query: &str) -> Vec<RepositoryEntry> {
        let session = self.session.lock().await;
        list_repositories::repositories(&session, query)
    }

    pub async fn preview_pattern(&self, source: &str) -> PatternPreviewState {
        let session = self.session.lock().await;
        preview_pattern::preview(&session, source)
    }

    pub async fn set_view(&self, view: View) {
        let mut session = self.session.lock().await;
        switch_view::set_view(&self.ports, &mut session, view).await;
    }

    pub async fn set_search_query(&self, query: &str) {
        let mut session = self.session.lock().await;
        build_display::set_query(&self.ports, &mut session, query).await;
    }

    pub async fn set_collapsed(&self, key: CollapseKey, collapsed: bool) {
        let mut session = self.session.lock().await;
        collapse::set_collapsed(&self.ports, &mut session, key, collapsed).await;
    }

    pub async fn set_repository_muted(&self, repository: RepositoryName, muted: bool) {
        let mut session = self.session.lock().await;
        mute_repository::set_muted(&self.ports, &mut session, repository, muted).await;
    }

    pub async fn set_bot_trusted(&self, login: Login, trusted: bool) {
        let mut session = self.session.lock().await;
        settings::set_bot_trusted(&self.ports, &mut session, login, trusted).await;
    }

    pub async fn set_dark_appearance(&self, appearance: DarkAppearance) {
        let mut session = self.session.lock().await;
        change_dark_appearance::set_dark_appearance(&self.ports, &mut session, appearance).await;
    }

    pub async fn set_fading(&self, fading: Fading) {
        let mut session = self.session.lock().await;
        change_fading::set_fading(&self.ports, &mut session, fading).await;
    }

    pub async fn set_language(&self, preference: LanguagePreference) {
        let mut session = self.session.lock().await;
        change_language::set_language(&self.ports, &mut session, preference).await;
    }

    pub async fn set_launch_at_login(&self, enabled: bool) -> Result<(), SystemError> {
        let mut session = self.session.lock().await;
        settings::set_launch_at_login(&self.ports, &mut session, enabled).await
    }

    pub async fn set_shortcut(&self, shortcut: Shortcut) -> Result<(), ShortcutError> {
        let mut session = self.session.lock().await;
        settings::set_shortcut(&self.ports, &mut session, shortcut).await
    }

    pub async fn save_patterns(&self, rules: Vec<PatternRule>) -> Result<(), SavePatternsError> {
        let mut session = self.session.lock().await;
        update_patterns::save_patterns(&self.ports, &mut session, rules).await
    }

    // Capture what the viewer saw before a running sync can finish.
    pub fn panel_closed(self: &Arc<Self>) -> impl Future<Output = ()> + use<> {
        let closed_at = self.ports.clock.now();
        let seen = self.seen.access();
        let state = self.clone();
        async move {
            let mut session = state.session.lock().await;
            panel_seen::record_panel_seen(&state.ports, &mut session, closed_at, &seen).await;
        }
    }
}
