use crate::{access_token::delete_credentials, errors::StoreError, ports::Ports, session::Session};

pub async fn log_out(ports: &Ports, session: &mut Session) -> Result<(), StoreError> {
    if let Some(account) = &session.account {
        delete_credentials(ports, account).await?;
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
    crate::build_display::publish(ports, session).await;
    Ok(())
}

#[cfg(test)]
mod tests;
