use crate::{
    build_display::publish, ports::Ports, session::Session, settings::change_panel_settings,
};
use pr_nudger_domain::settings::CollapseKey;

pub async fn set_collapsed(
    ports: &Ports,
    session: &mut Session,
    key: CollapseKey,
    collapsed: bool,
) {
    if session.signed_in().is_some_and(|s| !s.query().is_empty()) {
        publish(ports, session).await;
        return;
    }
    change_panel_settings(ports, session, |settings| {
        settings.set_collapsed(key, collapsed)
    })
    .await;
}
