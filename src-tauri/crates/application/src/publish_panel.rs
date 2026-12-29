use crate::{
    build_display::{current_locale, panel_state},
    ports::Ports,
    session::Session,
    view_state::TrayState,
};

pub(crate) async fn publish_panel(ports: &Ports, session: &Session, tray: Option<TrayState>) {
    let locale = current_locale(ports, session).await;
    if let Some(state) = tray {
        ports.tray.show(&state, &locale).await;
    }
    ports
        .screen_events
        .panel_changed(&panel_state(session, &locale))
        .await;
}
