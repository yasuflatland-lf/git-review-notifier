use crate::{
    credentials::{LoginMethod, SecretToken},
    errors::AuthError,
    ports::Ports,
    session::SyncFailure,
};
use grn_domain::identity::Account;

const RENEWAL_WINDOW_MS: i64 = 5 * 60 * 1000;

pub async fn usable_token(ports: &Ports, account: &Account) -> Result<SecretToken, SyncFailure> {
    access_token(ports, account, false).await
}

pub async fn renew_after_rejection(
    ports: &Ports,
    account: &Account,
) -> Result<SecretToken, SyncFailure> {
    access_token(ports, account, true).await
}

async fn access_token(
    ports: &Ports,
    account: &Account,
    rejected: bool,
) -> Result<SecretToken, SyncFailure> {
    let credentials = ports
        .credential_store
        .load(account)
        .await
        .map_err(|error| {
            eprintln!("load credentials: {error}");
            SyncFailure::GitHubFailing
        })?
        .ok_or(SyncFailure::LoginRevoked)?;

    if credentials.method == LoginMethod::PastedToken || credentials.refresh_token.is_none() {
        return if rejected {
            Err(SyncFailure::LoginRevoked)
        } else if credentials
            .expires_at
            .is_some_and(|expiry| expiry <= ports.clock.now())
        {
            Err(SyncFailure::LoginExpired)
        } else {
            Ok(credentials.access_token)
        };
    }
    if !rejected
        && credentials.expires_at.is_none_or(|expiry| {
            expiry.millis().saturating_sub(ports.clock.now().millis()) > RENEWAL_WINDOW_MS
        })
    {
        return Ok(credentials.access_token);
    }
    let renewed = ports
        .authentication
        .renew(account.host(), &credentials)
        .await
        .map_err(|error| match error {
            AuthError::Revoked => SyncFailure::LoginRevoked,
            AuthError::Offline => SyncFailure::Offline,
            AuthError::Unavailable => SyncFailure::GitHubFailing,
            AuthError::Expired | AuthError::Denied | AuthError::NotConfigured => {
                SyncFailure::LoginExpired
            }
        })?;
    if let Err(error) = ports.credential_store.save(account, &renewed).await {
        eprintln!("save renewed credentials: {error}");
    }
    Ok(renewed.access_token)
}

#[cfg(test)]
mod tests;
