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
    settings::{AccessScope, Settings},
};

fn signed_in() -> Session {
    let mut session = Session::new(ShippedLocales::new(vec!["en".into(), "fr".into()]).unwrap());
    session.complete_login(
        Settings::default_for(account()),
        AccessScope::PrivateIncluded,
        None,
    );
    session.signed_in_mut().unwrap().set_truncated(true);
    session
}

#[tokio::test]
async fn logout_clears_account_data_and_updates_both_surfaces() {
    let d = Doubles::default();
    let mut session = signed_in();
    let locales = session.shipped_locales().clone();
    let locale = Locale::new("fr", session.shipped_locales()).unwrap();
    d.system_languages.set(vec!["fr-CA".into()]);
    log_out(&d.ports(), &mut session).await.unwrap();
    assert_eq!(session.shipped_locales(), &locales);
    assert!(session.signed_in().is_none());
    assert_eq!(session.login_state(), LoginState::Idle);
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
async fn logout_removes_the_tokens_or_keeps_the_viewer_logged_in() {
    use crate::testing::fixtures::credentials;

    for failures in [3, 1] {
        let d = Doubles::default();
        let ports = d.ports();
        let mut session = signed_in();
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
        let result = log_out(&ports, &mut session).await;
        let stored = ports.credential_store.load(&account()).await.unwrap();
        if failures == 3 {
            assert!(result.is_err());
            assert_eq!(
                session.signed_in().map(|s| s.account().clone()),
                Some(account())
            );
            assert_eq!(stored, Some(credentials()));
        } else {
            assert_eq!(result, Ok(()));
            assert_eq!(session.signed_in().map(|s| s.account().clone()), None);
            assert_eq!(stored, None);
        }
    }
}
