use crate::{
    ports::Ports,
    session::{LoginState, Session},
    view_state::{PanelAccess, PanelState, TrayState},
};
use grn_domain::{
    display::DisplayTree,
    language::LanguagePreference,
    settings::{Settings, View},
};

pub(crate) async fn publish_panel(ports: &Ports, session: &Session, tray: Option<TrayState>) {
    let preference = session
        .settings
        .as_ref()
        .map_or(&LanguagePreference::MatchSystem, Settings::language);
    let locale = preference.resolve(
        &ports.system_languages.preferred().await,
        &session.shipped_locales,
    );
    if let Some(state) = tray {
        ports.tray.show(&state, &locale).await;
    }
    let access = match &session.login {
        LoginState::Idle if session.account.is_some() => PanelAccess::LoggedIn,
        state => PanelAccess::Login(state.clone()),
    };
    ports
        .screen_events
        .panel_changed(&PanelState {
            locale,
            access,
            account: session.account.clone(),
            avatar_url: session.avatar_url.clone(),
            view: session
                .settings
                .as_ref()
                .map_or(View::ForYou, Settings::view),
            query: session.query.clone(),
            // Issue #28 supplies the display builder.
            tree: DisplayTree::new(vec![], None),
            sync: session.sync.clone(),
            truncated: session.truncated,
        })
        .await;
}
