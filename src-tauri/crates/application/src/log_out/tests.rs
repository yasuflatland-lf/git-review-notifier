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

#[tokio::test]
async fn logout_clears_account_data_and_updates_both_surfaces_even_if_deletion_fails() {
    for fail in [false, true] {
        let d = Doubles::default();
        let mut session = Session {
            shipped_locales: ShippedLocales::new(vec!["en".into(), "fr".into()]).unwrap(),
            account: Some(account()),
            settings: Some(Settings::default_for(account())),
            tracked: Some(TrackedPullRequests::new(account())),
            login: LoginState::Done,
            truncated: true,
            ..Session::default()
        };
        let reset = Session {
            shipped_locales: session.shipped_locales.clone(),
            ..Session::default()
        };
        let locale = Locale::new("fr", &session.shipped_locales).unwrap();
        d.system_languages.set(vec!["fr-CA".into()]);
        if fail {
            d.credential_store
                .delete
                .push(Err(StoreError::Failed("locked".into())));
        }
        log_out(&d.ports(), &mut session).await;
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
}
