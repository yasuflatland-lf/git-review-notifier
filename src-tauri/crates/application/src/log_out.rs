use crate::{ports::Ports, publish_panel::publish_panel, session::Session, view_state::TrayState};
use grn_domain::attention::BadgeCount;

pub async fn log_out(ports: &Ports, session: &mut Session) {
    if let Some(account) = &session.account {
        if let Err(error) = ports.credential_store.delete(account).await {
            eprintln!("delete credentials: {error}");
        }
        if let Err(error) = ports.snapshot_store.delete(account).await {
            eprintln!("delete snapshot: {error}");
        }
    }
    if let Err(error) = ports.settings_store.save_current_account(None).await {
        eprintln!("clear current account: {error}");
    }
    *session = Session {
        shipped_locales: session.shipped_locales.clone(),
        ..Session::default()
    };
    let tray = TrayState {
        badge: BadgeCount::new(0),
        new_activity: false,
        cannot_fetch: true,
    };
    publish_panel(ports, session, Some(tray)).await;
}

#[cfg(test)]
mod tests;
