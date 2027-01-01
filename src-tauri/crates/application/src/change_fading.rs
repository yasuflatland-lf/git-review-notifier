use crate::{ports::Ports, session::Session, settings::change_settings};
use pr_nudger_domain::fading::Fading;

pub async fn set_fading(ports: &Ports, session: &mut Session, fading: Fading) {
    change_settings(ports, session, |settings| settings.set_fading(fading)).await;
}
