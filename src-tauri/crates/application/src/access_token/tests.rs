use super::*;
use crate::{
    credentials::Credentials,
    errors::StoreError,
    testing::{
        AuthenticationCall, CredentialStoreCall, Doubles,
        fixtures::{account, credentials},
    },
};
use grn_domain::time::Timestamp;

fn expiring(at: i64) -> Credentials {
    Credentials {
        expires_at: Some(Timestamp::new(at)),
        ..credentials()
    }
}

fn renewed() -> Credentials {
    Credentials {
        access_token: SecretToken::new("new-access".into()),
        refresh_token: Some(SecretToken::new("new-refresh".into())),
        ..expiring(900_000)
    }
}

#[tokio::test]
async fn keeps_tokens_outside_the_window_or_without_renewal() {
    let d = Doubles::default();
    d.clock.set(Timestamp::new(1000));
    for stored in [
        expiring(301_001),
        expiring(9_000_000),
        credentials(),
        Credentials {
            refresh_token: None,
            ..expiring(900_000)
        },
        Credentials {
            method: LoginMethod::PastedToken,
            ..expiring(900_000)
        },
    ] {
        d.credential_store.load.push(Ok(Some(stored.clone())));
        assert_eq!(
            usable_token(&d.ports(), &account()).await,
            Ok(UsableToken {
                token: stored.access_token,
                scope: stored.scope,
                renewed: false,
            })
        );
    }
    assert!(d.authentication.calls.get().is_empty());
}

#[tokio::test]
async fn expired_tokens_without_renewal_cannot_be_used() {
    for method in [LoginMethod::DeviceFlow, LoginMethod::PastedToken] {
        let d = Doubles::default();
        d.clock.set(Timestamp::new(1000));
        d.credential_store.load.push(Ok(Some(Credentials {
            method,
            refresh_token: None,
            ..expiring(1000)
        })));
        assert_eq!(
            usable_token(&d.ports(), &account()).await,
            Err(SyncFailure::LoginExpired)
        );
        assert!(d.authentication.calls.get().is_empty());
    }
}

#[tokio::test]
async fn rejected_token_gets_only_one_renewal_attempt() {
    let d = Doubles::default();
    d.credential_store.load.push(Ok(Some(credentials())));
    d.authentication.renew.push(Err(AuthError::Unavailable));
    assert_eq!(
        renew_after_rejection(&d.ports(), &account()).await,
        Err(SyncFailure::GitHubFailing)
    );
    assert_eq!(d.authentication.calls.get().len(), 1);
}

#[tokio::test]
async fn renews_and_saves_both_tokens_at_five_minutes_or_less() {
    for expiry in [301_000, 300_999, 500] {
        let d = Doubles::default();
        d.clock.set(Timestamp::new(1000));
        d.credential_store.load.push(Ok(Some(expiring(expiry))));
        d.authentication.renew.push(Ok(renewed()));
        assert_eq!(
            usable_token(&d.ports(), &account()).await,
            Ok(UsableToken {
                token: renewed().access_token,
                scope: renewed().scope,
                renewed: true,
            })
        );
        assert_eq!(
            d.authentication.calls.get(),
            [AuthenticationCall::Renew(
                account().host().clone(),
                expiring(expiry)
            )]
        );
        assert_eq!(
            d.credential_store.calls.get(),
            [
                CredentialStoreCall::Load(account()),
                CredentialStoreCall::Save(account(), renewed())
            ]
        );
    }
}

#[tokio::test]
async fn rejection_forces_renewal_and_retries_a_failed_save() {
    let d = Doubles::default();
    d.credential_store.load.push(Ok(Some(expiring(900_000))));
    d.authentication.renew.push(Ok(renewed()));
    d.credential_store
        .save
        .push(Err(StoreError::Failed("locked".into())));
    assert_eq!(
        renew_after_rejection(&d.ports(), &account()).await,
        Ok((renewed().access_token, renewed().scope))
    );
    assert_eq!(
        d.credential_store.calls.get(),
        [
            CredentialStoreCall::Load(account()),
            CredentialStoreCall::Save(account(), renewed()),
            CredentialStoreCall::Save(account(), renewed())
        ]
    );
    assert_eq!(
        usable_token(&d.ports(), &account()).await,
        Ok(UsableToken {
            token: renewed().access_token,
            scope: renewed().scope,
            renewed: false,
        })
    );
    assert_eq!(
        d.ports().credential_store.load(&account()).await.unwrap(),
        Some(renewed())
    );
    assert_eq!(d.authentication.calls.get().len(), 1);
}

#[tokio::test]
async fn three_failed_saves_still_return_the_renewed_access_token() {
    let d = Doubles::default();
    d.credential_store.load.push(Ok(Some(expiring(1))));
    d.authentication.renew.push(Ok(renewed()));
    for _ in 0..3 {
        d.credential_store
            .save
            .push(Err(StoreError::Failed("locked".into())));
    }
    assert_eq!(
        usable_token(&d.ports(), &account()).await,
        Ok(UsableToken {
            token: renewed().access_token,
            scope: renewed().scope,
            renewed: true,
        })
    );
    assert_eq!(
        d.credential_store.calls.get(),
        [
            CredentialStoreCall::Load(account()),
            CredentialStoreCall::Save(account(), renewed()),
            CredentialStoreCall::Save(account(), renewed()),
            CredentialStoreCall::Save(account(), renewed())
        ]
    );
}

#[tokio::test]
async fn rejection_without_a_refresh_token_requires_login() {
    let d = Doubles::default();
    d.credential_store.load.push(Ok(Some(Credentials {
        refresh_token: None,
        ..credentials()
    })));
    assert_eq!(
        renew_after_rejection(&d.ports(), &account()).await,
        Err(SyncFailure::LoginRevoked)
    );
    assert!(d.authentication.calls.get().is_empty());
}

#[tokio::test]
async fn distinguishes_missing_credentials_from_an_unavailable_store() {
    let d = Doubles::default();
    assert_eq!(
        usable_token(&d.ports(), &account()).await,
        Err(SyncFailure::LoginRevoked)
    );
    d.credential_store
        .load
        .push(Err(StoreError::Failed("locked".into())));
    assert_eq!(
        usable_token(&d.ports(), &account()).await,
        Err(SyncFailure::GitHubFailing)
    );
}

#[tokio::test]
async fn renewal_reports_the_cause_without_discarding_credentials() {
    for (error, failure) in [
        (AuthError::Revoked, SyncFailure::LoginRevoked),
        (AuthError::Offline, SyncFailure::Offline),
        (AuthError::Unavailable, SyncFailure::GitHubFailing),
        (AuthError::Expired, SyncFailure::LoginExpired),
        (AuthError::Denied, SyncFailure::LoginExpired),
        (AuthError::NotConfigured, SyncFailure::LoginExpired),
    ] {
        let d = Doubles::default();
        d.credential_store.load.push(Ok(Some(expiring(1))));
        d.authentication.renew.push(Err(error));
        assert_eq!(usable_token(&d.ports(), &account()).await, Err(failure));
        assert_eq!(
            d.credential_store.calls.get(),
            [CredentialStoreCall::Load(account())]
        );
    }
}
