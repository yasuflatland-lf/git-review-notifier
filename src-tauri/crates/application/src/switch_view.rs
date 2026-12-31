use crate::{ports::Ports, session::Session, settings::change_settings};
use grn_domain::settings::View;

pub async fn set_view(ports: &Ports, session: &mut Session, view: View) {
    change_settings(ports, session, |settings| settings.set_view(view)).await;
}
