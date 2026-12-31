use crate::{access_token::delete_credentials, errors::StoreError, ports::Ports, session::Session};

pub async fn log_out(ports: &Ports, session: &mut Session) -> Result<(), StoreError> {
    if let Some(signed_in) = session.signed_in() {
        let account = signed_in.account();
        delete_credentials(ports, account).await?;
        if let Err(error) = ports.snapshot_store.delete(account).await {
            tracing::warn!(%error, "Could not delete the snapshot");
        }
    }
    if let Err(error) = ports.settings_store.save_current_account(None).await {
        tracing::warn!(%error, "Could not clear the current account");
    }
    session.log_out();
    crate::build_display::publish(ports, session).await;
    Ok(())
}

#[cfg(test)]
mod tests;
