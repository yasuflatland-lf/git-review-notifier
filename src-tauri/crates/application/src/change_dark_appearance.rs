use crate::{ports::Ports, session::Session, settings::change_settings};
use pr_nudger_domain::appearance::DarkAppearance;

pub async fn set_dark_appearance(ports: &Ports, session: &mut Session, appearance: DarkAppearance) {
    change_settings(ports, session, |settings| {
        settings.set_dark_appearance(appearance)
    })
    .await;
}
