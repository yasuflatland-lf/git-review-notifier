use super::*;
use crate::{
    errors::StoreError,
    ports::CredentialStore,
    testing::{
        AuthenticationCall, CredentialStoreCall, Doubles,
        fixtures::{account, credentials},
    },
};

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

#[test]
fn decision_for_every_combination() {
    let now = 1_000_000;
    let expiries = [
        None,
        Some(now - 1),
        Some(now),
        Some(now + 1),
        Some(now + 299_999),
        Some(now + 300_000),
        Some(now + 300_001),
    ];
    for method in [LoginMethod::DeviceFlow, LoginMethod::PastedToken] {
        for has_refresh in [false, true] {
            let renewable = method == LoginMethod::DeviceFlow && has_refresh;
            for rejected in [false, true] {
                for expires_at in expiries {
                    let stored = Credentials {
                        method: method.clone(),
                        refresh_token: has_refresh.then(|| SecretToken::new("refresh".into())),
                        expires_at: expires_at.map(Timestamp::new),
                        ..credentials()
                    };
                    let expected = match (renewable, rejected, expires_at) {
                        (false, true, _) => TokenDecision::LoginRevoked,
                        (false, false, Some(at)) if at <= now => TokenDecision::LoginExpired,
                        (false, false, _) => TokenDecision::Use,
                        (true, true, _) => TokenDecision::Renew,
                        (true, false, Some(at)) if at <= now + 300_000 => TokenDecision::Renew,
                        (true, false, _) => TokenDecision::Use,
                    };
                    assert_eq!(
                        decide(&stored, Timestamp::new(now), rejected),
                        expected,
                        "method={method:?}, has_refresh={has_refresh}, rejected={rejected}, expires_at={expires_at:?}"
                    );
                }
            }
        }
    }
}

#[tokio::test]
async fn use_and_login_decisions_need_no_renewal_call() {
    let d = Doubles::default();
    d.clock.set(Timestamp::new(1000));
    let stored = credentials();
    d.credential_store.load.push(Ok(Some(stored.clone())));
    assert_eq!(
        usable_token(&d.ports(), &account()).await,
        Ok(UsableToken {
            token: stored.access_token,
            scope: stored.scope,
            renewed: false,
        })
    );

    d.credential_store.load.push(Ok(Some(Credentials {
        refresh_token: None,
        ..expiring(1000)
    })));
    assert_eq!(
        usable_token(&d.ports(), &account()).await,
        Err(SyncFailure::LoginExpired)
    );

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
async fn rejected_token_gets_only_one_renewal_attempt() {
    let d = Doubles::default();
    d.credential_store.load.push(Ok(Some(credentials())));
    d.authentication.renew.push(Err(RenewError::Unavailable));
    assert_eq!(
        renew_after_rejection(&d.ports(), &account()).await,
        Err(SyncFailure::GitHubFailing)
    );
    assert_eq!(d.authentication.calls.get().len(), 1);
}

#[tokio::test]
async fn renewal_sends_the_stored_credentials_and_saves_the_new_ones() {
    let d = Doubles::default();
    d.clock.set(Timestamp::new(1000));
    d.credential_store
        .save(&account(), &expiring(500))
        .await
        .unwrap();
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
            expiring(500)
        )]
    );
    assert_eq!(
        d.credential_store.calls.get(),
        [
            CredentialStoreCall::Save(account(), expiring(500)),
            CredentialStoreCall::Load(account()),
            CredentialStoreCall::Replace(account(), expiring(500), renewed())
        ]
    );
}

#[tokio::test]
async fn rejection_forces_renewal_and_retries_a_failed_save() {
    let d = Doubles::default();
    d.credential_store
        .save(&account(), &expiring(900_000))
        .await
        .unwrap();
    d.authentication.renew.push(Ok(renewed()));
    d.credential_store
        .replace
        .push(Err(StoreError::Failed("locked".into())));
    assert_eq!(
        renew_after_rejection(&d.ports(), &account()).await,
        Ok((renewed().access_token, renewed().scope))
    );
    assert_eq!(
        d.credential_store.calls.get(),
        [
            CredentialStoreCall::Save(account(), expiring(900_000)),
            CredentialStoreCall::Load(account()),
            CredentialStoreCall::Replace(account(), expiring(900_000), renewed()),
            CredentialStoreCall::Replace(account(), expiring(900_000), renewed())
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
            .replace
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
            CredentialStoreCall::Replace(account(), expiring(1), renewed()),
            CredentialStoreCall::Replace(account(), expiring(1), renewed()),
            CredentialStoreCall::Replace(account(), expiring(1), renewed())
        ]
    );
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
        (RenewError::Offline, SyncFailure::Offline),
        (RenewError::Unavailable, SyncFailure::GitHubFailing),
        (RenewError::Expired, SyncFailure::LoginExpired),
        (RenewError::Denied, SyncFailure::LoginExpired),
        (RenewError::NotConfigured, SyncFailure::LoginExpired),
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

/// A login that needs renewal, loaded before a logout or a new login changed the store.
fn loads_credentials_that_are_about_to_be_replaced() -> Doubles {
    let d = Doubles::default();
    d.clock.set(Timestamp::new(1000));
    d.credential_store.load.push(Ok(Some(expiring(1000))));
    d.authentication.renew.push(Ok(renewed()));
    d
}

#[tokio::test]
async fn a_renewal_does_not_bring_back_tokens_deleted_while_it_ran() {
    let d = loads_credentials_that_are_about_to_be_replaced();

    usable_token(&d.ports(), &account()).await.unwrap();

    assert_eq!(d.credential_store.load(&account()).await, Ok(None));
}

#[tokio::test]
async fn a_renewal_does_not_overwrite_tokens_saved_while_it_ran() {
    let d = loads_credentials_that_are_about_to_be_replaced();
    let from_new_login = credentials();
    d.credential_store
        .save(&account(), &from_new_login)
        .await
        .unwrap();

    usable_token(&d.ports(), &account()).await.unwrap();

    assert_eq!(
        d.credential_store.load(&account()).await,
        Ok(Some(from_new_login))
    );
}
