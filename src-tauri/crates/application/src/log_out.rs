use crate::{access_token::delete_credentials, errors::StoreError, ports::Ports, session::Session};

pub async fn log_out(ports: &Ports, session: &mut Session) -> Result<(), StoreError> {
    if let Some(signed_in) = session.signed_in() {
        let account = signed_in.account();
        delete_credentials(ports, account).await?;
        if let Err(error) = ports.snapshot_store.delete(account).await {
            eprintln!("delete snapshot: {error}");
        }
    }
    if let Err(error) = ports.settings_store.save_current_account(None).await {
        eprintln!("clear current account: {error}");
    }
    session.log_out();
    crate::build_display::publish(ports, session).await;
    Ok(())
}

#[cfg(test)]
mod tests;
