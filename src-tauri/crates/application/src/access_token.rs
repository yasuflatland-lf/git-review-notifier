use crate::{
    credentials::{Credentials, LoginMethod, SecretToken},
    errors::StoreError,
    ports::{Ports, RenewError},
    session::SyncFailure,
};
use pr_nudger_domain::{
    identity::Account,
    settings::AccessScope,
    time::{Millis, Timestamp},
};

const STORE_ATTEMPTS: usize = 3;
const RENEWAL_WINDOW: Millis = Millis::new(5 * 60 * 1_000);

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TokenDecision {
    Use,
    Renew,
    LoginExpired,
    LoginRevoked,
}

fn decide(credentials: &Credentials, now: Timestamp, rejected: bool) -> TokenDecision {
    if credentials.method == LoginMethod::DeviceFlow && credentials.refresh_token.is_some() {
        if rejected
            || credentials
                .expires_at
                .is_some_and(|expiry| expiry.since(now) <= RENEWAL_WINDOW)
        {
            return TokenDecision::Renew;
        }
    } else if rejected {
        return TokenDecision::LoginRevoked;
    } else if credentials.expires_at.is_some_and(|expiry| expiry <= now) {
        return TokenDecision::LoginExpired;
    }
    TokenDecision::Use
}

impl From<RenewError> for SyncFailure {
    fn from(error: RenewError) -> Self {
        match error {
            RenewError::Offline => Self::Offline,
            RenewError::Unavailable => Self::GitHubFailing,
            RenewError::Expired | RenewError::Denied | RenewError::NotConfigured => {
                Self::LoginExpired
            }
        }
    }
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
            tracing::warn!(%error, "Could not load credentials");
            SyncFailure::GitHubFailing
        })?
        .ok_or(SyncFailure::LoginRevoked)?;

    match decide(&credentials, ports.clock.now(), rejected) {
        TokenDecision::Use => {
            return Ok(UsableToken {
                token: credentials.access_token,
                scope: credentials.scope,
                renewed: false,
            });
        }
        TokenDecision::LoginExpired => return Err(SyncFailure::LoginExpired),
        TokenDecision::LoginRevoked => return Err(SyncFailure::LoginRevoked),
        TokenDecision::Renew => {}
    }
    let renewed = ports
        .authentication
        .renew(account.host(), &credentials)
        .await?;
    // A logout or a new login may have changed the store during the renewal.
    for attempt in 1..=STORE_ATTEMPTS {
        match ports
            .credential_store
            .replace(account, &credentials, &renewed)
            .await
        {
            Ok(_) => break,
            Err(error) if attempt == STORE_ATTEMPTS => {
                tracing::warn!(%error, "Could not save renewed credentials")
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
