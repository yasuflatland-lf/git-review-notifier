use super::*;
use crate::{
    errors::StoreError,
    session::LoginState,
    testing::{
        CredentialStoreCall, Doubles, ScreenEventsCall, SettingsStoreCall, SnapshotStoreCall,
        fixtures::account,
    },
    view_state::{PanelAccess, TrayState},
};
use grn_domain::{
    attention::BadgeCount,
    language::{Locale, ShippedLocales},
    settings::Settings,
    tracking::TrackedPullRequests,
};

fn signed_in() -> Session {
    Session {
        shipped_locales: ShippedLocales::new(vec!["en".into(), "fr".into()]).unwrap(),
        account: Some(account()),
        settings: Some(Settings::default_for(account())),
        tracked: Some(TrackedPullRequests::new(account())),
        login: LoginState::Done,
        truncated: true,
        ..Session::default()
    }
}

#[tokio::test]
async fn logout_clears_account_data_and_updates_both_surfaces() {
    let d = Doubles::default();
    let mut session = signed_in();
    let reset = Session {
        shipped_locales: session.shipped_locales.clone(),
        ..Session::default()
    };
    let locale = Locale::new("fr", &session.shipped_locales).unwrap();
    d.system_languages.set(vec!["fr-CA".into()]);
    log_out(&d.ports(), &mut session).await.unwrap();
    assert_eq!(session, reset);
    assert_eq!(
        d.credential_store.calls.get(),
        [CredentialStoreCall::Delete(account())]
    );
    assert_eq!(
        d.snapshot_store.calls.get(),
        [SnapshotStoreCall::Delete(account())]
    );
    assert_eq!(
        d.settings_store.calls.get(),
        [SettingsStoreCall::SaveCurrentAccount(None)]
    );
    assert_eq!(
        d.tray.calls.get(),
        [(
            TrayState {
                badge: BadgeCount::new(0),
                new_activity: false,
                cannot_fetch: true
            },
            locale.clone()
        )]
    );
    let calls = d.screen_events.calls.get();
    let [ScreenEventsCall::PanelChanged(panel)] = calls.as_slice() else {
        panic!("expected one panel update")
    };
    assert_eq!(panel.locale, locale);
    assert_eq!(panel.account, None);
    assert_eq!(panel.access, PanelAccess::Login(LoginState::Idle));
}

#[tokio::test]
async fn logout_leaves_everything_unchanged_after_three_failed_deletions() {
    let d = Doubles::default();
    let mut session = signed_in();
    let before = session.clone();
    let error = StoreError::Failed("locked".into());
    for _ in 0..3 {
        d.credential_store.delete.push(Err(error.clone()));
    }

    assert_eq!(log_out(&d.ports(), &mut session).await, Err(error));
    assert_eq!(session, before);
    assert_eq!(
        d.credential_store.calls.get(),
        vec![CredentialStoreCall::Delete(account()); 3]
    );
    assert!(d.snapshot_store.calls.get().is_empty());
    assert!(d.settings_store.calls.get().is_empty());
    assert!(d.tray.calls.get().is_empty());
    assert!(d.screen_events.calls.get().is_empty());
}

#[tokio::test]
async fn logout_never_leaves_tokens_behind() {
    use crate::testing::fixtures::credentials;

    for failures in [3, 1] {
        let d = Doubles::default();
        let ports = d.ports();
        let mut session = Session {
            account: Some(account()),
            login: LoginState::Done,
            ..Session::default()
        };
        ports
            .credential_store
            .save(&account(), &credentials())
            .await
            .unwrap();
        for _ in 0..failures {
            d.credential_store
                .delete
                .push(Err(StoreError::Failed("locked".into())));
        }
        _ = log_out(&ports, &mut session).await;
        let stored = ports.credential_store.load(&account()).await.unwrap();
        if failures == 3 {
            assert!(session.account == Some(account()) || stored.is_none());
        } else {
            assert_eq!(session.account, None);
            assert_eq!(stored, None);
        }
    }
}
