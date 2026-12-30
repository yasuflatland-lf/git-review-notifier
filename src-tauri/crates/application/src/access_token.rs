use crate::{
    credentials::{LoginMethod, SecretToken},
    errors::{AuthError, StoreError},
    ports::Ports,
    session::SyncFailure,
};
use grn_domain::{identity::Account, settings::AccessScope};

const STORE_ATTEMPTS: usize = 3;
const RENEWAL_WINDOW_MS: i64 = 5 * 60 * 1000;

/// Deletes the account's credentials, trying up to `STORE_ATTEMPTS` times.
pub(crate) async fn delete_credentials(ports: &Ports, account: &Account) -> Result<(), StoreError> {
    for _ in 1..STORE_ATTEMPTS {
        if ports.credential_store.delete(account).await.is_ok() {
            return Ok(());
        }
    }
    ports.credential_store.delete(account).await
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UsableToken {
    pub token: SecretToken,
    pub scope: AccessScope,
    /// This call renewed the token.
    pub renewed: bool,
}

pub async fn usable_token(ports: &Ports, account: &Account) -> Result<UsableToken, SyncFailure> {
    access_token(ports, account, false).await
}

pub async fn renew_after_rejection(
    ports: &Ports,
    account: &Account,
) -> Result<(SecretToken, AccessScope), SyncFailure> {
    let renewed = access_token(ports, account, true).await?;
    Ok((renewed.token, renewed.scope))
}

async fn access_token(
    ports: &Ports,
    account: &Account,
    rejected: bool,
) -> Result<UsableToken, SyncFailure> {
    let credentials = ports
        .credential_store
        .load(account)
        .await
        .map_err(|error| {
            eprintln!("load credentials: {error}");
            SyncFailure::GitHubFailing
        })?
        .ok_or(SyncFailure::LoginRevoked)?;

    let expires_within = |window_ms: i64| {
        credentials.expires_at.is_some_and(|expiry| {
            expiry.millis().saturating_sub(ports.clock.now().millis()) <= window_ms
        })
    };
    let renewable =
        credentials.method == LoginMethod::DeviceFlow && credentials.refresh_token.is_some();
    if !renewable {
        if rejected {
            return Err(SyncFailure::LoginRevoked);
        }
        if expires_within(0) {
            return Err(SyncFailure::LoginExpired);
        }
    }
    if !renewable || (!rejected && !expires_within(RENEWAL_WINDOW_MS)) {
        return Ok(UsableToken {
            token: credentials.access_token,
            scope: credentials.scope,
            renewed: false,
        });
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
    for attempt in 1..=STORE_ATTEMPTS {
        match ports.credential_store.save(account, &renewed).await {
            Ok(()) => break,
            Err(error) if attempt == STORE_ATTEMPTS => {
                eprintln!("save renewed credentials: {error}")
            }
            Err(_) => continue,
        }
    }
    Ok(UsableToken {
        token: renewed.access_token,
        scope: renewed.scope,
        renewed: true,
    })
}

#[cfg(test)]
mod tests;
