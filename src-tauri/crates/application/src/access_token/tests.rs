use super::*;
use crate::testing::strategies;
use crate::{
    errors::StoreError,
    ports::CredentialStore,
    testing::{
        AuthenticationCall, CredentialStoreCall, Doubles,
        fixtures::{account, credentials},
    },
};
use proptest::{prelude::*, sample::select};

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
fn deleting_credentials_succeeds_within_three_attempts() {
    strategies::runtime().block_on(async {
        for failures in 0..=3 {
            let d = Doubles::default();
            let store = &d.credential_store;
            store.save(&account(), &credentials()).await.unwrap();
            for _ in 0..failures {
                store.delete.push(Err(StoreError::Failed("locked".into())));
            }
            let result = delete_credentials(&d.ports(), &account()).await;
            assert_eq!(result.is_ok(), failures < 3);
            assert_eq!(
                &store.calls.get()[1..],
                vec![CredentialStoreCall::Delete(account()); (failures + 1).min(3)]
            );
            assert_eq!(
                store.load(&account()).await.unwrap(),
                result.is_err().then(credentials)
            );
        }
    });
}

#[test]
fn renewed_credentials_are_saved_within_three_attempts() {
    strategies::runtime().block_on(async {
        for failures in 0..=3 {
            for rejected in [false, true] {
                let d = Doubles::default();
                let store = &d.credential_store;
                let stored = expiring(if rejected { 900_000 } else { 1 });
                store.save(&account(), &stored).await.unwrap();
                d.authentication.renew.push(Ok(renewed()));
                for _ in 0..failures {
                    store.replace.push(Err(StoreError::Failed("locked".into())));
                }
                let token = if rejected {
                    renew_after_rejection(&d.ports(), &account()).await.unwrap()
                } else {
                    let usable = usable_token(&d.ports(), &account()).await.unwrap();
                    assert!(usable.renewed);
                    (usable.token, usable.scope)
                };
                assert_eq!(token, (renewed().access_token, renewed().scope));
                let calls = store.calls.get();
                assert_eq!(calls[1], CredentialStoreCall::Load(account()));
                assert_eq!(
                    &calls[2..],
                    vec![
                        CredentialStoreCall::Replace(account(), stored.clone(), renewed());
                        (failures + 1).min(3)
                    ]
                );
                assert_eq!(
                    store.load(&account()).await.unwrap(),
                    Some(if failures < 3 { renewed() } else { stored })
                );
            }
        }
    });
}

fn time() -> impl Strategy<Value = i64> {
    prop_oneof![any::<i64>(), Just(i64::MIN), Just(i64::MAX)]
}

proptest! {
    #![proptest_config(strategies::config())]

    #[test]
    fn the_decision_follows_the_renewal_rules_at_any_time(
        method in select(vec![LoginMethod::DeviceFlow, LoginMethod::PastedToken]),
        has_refresh in any::<bool>(),
        rejected in any::<bool>(),
        (now, expiry) in time().prop_flat_map(|now| {
            let near = select(vec![-1, 0, 1, 299_999, 300_000, 300_001])
                .prop_map(move |offset| now.saturating_add(offset));
            (Just(now), prop::option::of(prop_oneof![time(), near]))
        }),
    ) {
        let renewable = method == LoginMethod::DeviceFlow && has_refresh;
        let stored = Credentials {
            method,
            refresh_token: has_refresh.then(|| SecretToken::new("refresh".into())),
            expires_at: expiry.map(Timestamp::new),
            ..credentials()
        };
        let remaining = expiry.map(|at| i128::from(at) - i128::from(now));
        let expected = match (renewable, rejected, remaining) {
            (true, true, _) => TokenDecision::Renew,
            (true, false, Some(ms)) if ms <= 300_000 => TokenDecision::Renew,
            (false, true, _) => TokenDecision::LoginRevoked,
            (false, false, Some(ms)) if ms <= 0 => TokenDecision::LoginExpired,
            _ => TokenDecision::Use,
        };
        prop_assert_eq!(decide(&stored, Timestamp::new(now), rejected), expected);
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
