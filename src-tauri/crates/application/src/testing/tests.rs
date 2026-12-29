use super::*;
use crate::{
    credentials::{Credentials, DeviceLogin, LoginMethod, LoginPoll, SecretToken},
    errors::{AuthError, ShortcutError, StoreError, SystemError},
    fetched::Fetched,
    session::{LoginCode, LoginState, PendingLogin, Session},
    view_state::{PanelAccess, PanelState, SettingsState, TrayState},
};
use grn_domain::{
    activity::AbsenceSummary,
    attention::BadgeCount,
    display::DisplayTree,
    identity::{Account, Host, Login, Viewer},
    language::Locale,
    notification::{Notification, NotificationContent, NotificationIcon, NotificationTarget},
    open_target::OpenTarget,
    pull_request::Snapshot,
    settings::{AccessScope, Settings, View},
    time::Timestamp,
    tracking::TrackedPullRequests,
};
use std::time::Duration;

fn credentials() -> Credentials {
    Credentials {
        access_token: SecretToken::new("access-secret".into()),
        refresh_token: Some(SecretToken::new("refresh-secret".into())),
        expires_at: None,
        scope: AccessScope::PrivateIncluded,
        method: LoginMethod::DeviceFlow,
    }
}

fn device_login() -> DeviceLogin {
    DeviceLogin {
        user_code: "ABCD-EFGH".into(),
        verification: OpenTarget::new(
            "https://github.com/login/device",
            &Host::new("github.com").unwrap(),
        )
        .unwrap(),
        expires_at: Timestamp::new(900_000),
        interval: Duration::from_secs(5),
        device_code: SecretToken::new("device-secret".into()),
    }
}

#[test]
fn default_session_ships_only_english_and_has_no_pending_login() {
    let session = Session::default();
    assert_eq!(session.shipped_locales.tags(), ["en"]);
    assert_eq!(session.pending_login, None);
}

#[tokio::test]
async fn pending_login_keeps_the_requested_scope_and_publishes_only_the_display_code() {
    let doubles = Doubles::default();
    let pending = PendingLogin {
        code: device_login(),
        scope: AccessScope::PublicOnly,
    };
    let session = Session {
        login: LoginState::ShowingCode(LoginCode::from(&pending.code)),
        pending_login: Some(pending),
        ..Session::default()
    };
    let pending = session.pending_login.unwrap();
    assert_eq!(pending.scope, AccessScope::PublicOnly);
    assert_eq!(session.scope, AccessScope::PrivateIncluded);

    let panel = PanelState {
        locale: Locale::new("en", &session.shipped_locales).unwrap(),
        access: PanelAccess::Login(session.login),
        account: session.account,
        avatar_url: session.avatar_url,
        view: View::ForYou,
        query: session.query,
        tree: DisplayTree::new(vec![], None),
        sync: session.sync,
        truncated: session.truncated,
    };
    doubles.ports().screen_events.panel_changed(&panel).await;
    let calls = doubles.screen_events.calls.get();
    let [ScreenEventsCall::PanelChanged(panel)] = calls.as_slice() else {
        panic!("expected one panel change");
    };
    let PanelAccess::Login(LoginState::ShowingCode(code)) = &panel.access else {
        panic!("expected a login code");
    };
    let LoginCode {
        user_code,
        verification,
        expires_at,
    } = code;
    assert_eq!(user_code, &pending.code.user_code);
    assert_eq!(verification, &pending.code.verification);
    assert_eq!(expires_at, &pending.code.expires_at);
}

#[test]
fn debug_redacts_access_refresh_and_device_tokens() {
    let credentials = credentials();
    let login = device_login();
    assert_eq!(credentials.access_token.expose(), "access-secret");
    let debug = format!("{:?} {credentials:?} {login:?}", credentials.access_token);
    for secret in ["access-secret", "refresh-secret", "device-secret"] {
        assert!(!debug.contains(secret));
    }
}

fn account() -> Account {
    Account::new(
        Host::new("github.com").unwrap(),
        Login::new("mika").unwrap(),
    )
}

#[tokio::test]
async fn fetch_records_the_account_and_token_at_the_fixed_time() {
    let doubles = Doubles::default();
    let ports = doubles.ports();
    let account = account();
    let credentials = credentials();
    doubles.clock.set(Timestamp::new(10));
    doubles.clock.advance(Duration::from_secs(1));
    let now = ports.clock.now();
    assert_eq!(now, Timestamp::new(1010));
    assert_eq!(doubles.clock.calls.get(), [()]);

    let fetched = Fetched {
        snapshot: Snapshot::new(now, Viewer::new(account.clone()), vec![]).unwrap(),
        truncated: true,
    };
    doubles.pull_request_source.fetch.push(Ok(fetched.clone()));
    assert_eq!(
        ports
            .pull_request_source
            .fetch(&account, &credentials.access_token, None)
            .await,
        Ok(fetched)
    );
    assert_eq!(
        doubles.pull_request_source.calls.get(),
        [(account.clone(), credentials.access_token.clone(), None)]
    );
}

#[tokio::test]
async fn authentication_records_requests_and_returns_scripted_results() {
    let doubles = Doubles::default();
    let ports = doubles.ports();
    let auth = &ports.authentication;
    let fake = &doubles.authentication;
    let host = Host::new("github.com").unwrap();
    let credentials = credentials();
    let login = device_login();
    fake.start_device_login.push(Ok(login.clone()));
    fake.poll_device_login.push(Ok(LoginPoll::Pending));
    fake.poll_device_login
        .push(Ok(LoginPoll::Granted(credentials.clone())));
    fake.check_token.push(Err(AuthError::Expired));
    fake.renew.push(Err(AuthError::Revoked));

    assert_eq!(
        auth.start_device_login(&host, credentials.scope).await,
        Ok(login.clone())
    );
    assert_eq!(auth.poll_device_login(&login).await, Ok(LoginPoll::Pending));
    assert_eq!(
        auth.poll_device_login(&login).await,
        Ok(LoginPoll::Granted(credentials.clone()))
    );
    assert_eq!(
        auth.check_token(&host, &credentials.access_token).await,
        Err(AuthError::Expired)
    );
    assert_eq!(
        auth.renew(&host, &credentials).await,
        Err(AuthError::Revoked)
    );
    assert_eq!(
        fake.calls.get(),
        [
            AuthenticationCall::StartDeviceLogin(host.clone(), credentials.scope),
            AuthenticationCall::PollDeviceLogin(login.clone()),
            AuthenticationCall::PollDeviceLogin(login),
            AuthenticationCall::CheckToken(host.clone(), credentials.access_token.clone()),
            AuthenticationCall::Renew(host, credentials),
        ]
    );
}

#[tokio::test]
async fn failed_save_preserves_stored_credentials() {
    let doubles = Doubles::default();
    let ports = doubles.ports();
    let account = account();
    let credentials = credentials();
    doubles.credential_store.save.push(Ok(()));
    let store = &ports.credential_store;
    store.save(&account, &credentials).await.unwrap();
    let error = StoreError::Failed("disk full".into());
    doubles.credential_store.save.push(Err(error.clone()));
    let mut replacement = credentials.clone();
    replacement.refresh_token = None;
    assert_eq!(store.save(&account, &replacement).await, Err(error));
    assert_eq!(store.load(&account).await, Ok(Some(credentials.clone())));
    store.delete(&account).await.unwrap();
    assert_eq!(store.load(&account).await, Ok(None));
    assert_eq!(
        doubles.credential_store.calls.get(),
        [
            CredentialStoreCall::Save(account.clone(), credentials),
            CredentialStoreCall::Save(account.clone(), replacement),
            CredentialStoreCall::Load(account.clone()),
            CredentialStoreCall::Delete(account.clone()),
            CredentialStoreCall::Load(account.clone()),
        ]
    );
}

#[tokio::test]
async fn credential_store_reports_load_and_delete_errors_without_losing_credentials() {
    let doubles = Doubles::default();
    let ports = doubles.ports();
    let store = &ports.credential_store;
    let account = account();
    let credentials = credentials();
    store.save(&account, &credentials).await.unwrap();
    let error = StoreError::Failed("store locked".into());
    doubles.credential_store.load.push(Err(error.clone()));
    assert_eq!(store.load(&account).await, Err(error.clone()));
    doubles.credential_store.delete.push(Err(error.clone()));
    assert_eq!(store.delete(&account).await, Err(error));
    assert_eq!(store.load(&account).await, Ok(Some(credentials)));
}

#[tokio::test]
async fn snapshot_scripts_override_one_call_at_a_time() {
    let doubles = Doubles::default();
    let ports = doubles.ports();
    let account = account();
    let tracked = TrackedPullRequests::new(account.clone());
    ports.snapshot_store.save(&tracked).await.unwrap();
    assert_eq!(
        ports.snapshot_store.load(&account).await,
        Ok(Some(tracked.clone()))
    );
    let error = StoreError::Failed("read only".into());
    doubles.snapshot_store.delete.push(Err(error.clone()));
    doubles.snapshot_store.delete.push(Ok(()));
    doubles.snapshot_store.load.push(Ok(None));
    assert_eq!(ports.snapshot_store.delete(&account).await, Err(error));
    assert_eq!(ports.snapshot_store.load(&account).await, Ok(None));
    assert_eq!(
        ports.snapshot_store.load(&account).await,
        Ok(Some(tracked.clone()))
    );
    ports.snapshot_store.delete(&account).await.unwrap();
    assert_eq!(ports.snapshot_store.load(&account).await, Ok(None));
    assert_eq!(
        doubles.snapshot_store.calls.get(),
        [
            SnapshotStoreCall::Save(Box::new(tracked)),
            SnapshotStoreCall::Load(account.clone()),
            SnapshotStoreCall::Delete(account.clone()),
            SnapshotStoreCall::Load(account.clone()),
            SnapshotStoreCall::Load(account.clone()),
            SnapshotStoreCall::Delete(account.clone()),
            SnapshotStoreCall::Load(account.clone())
        ]
    );
}

#[tokio::test]
async fn settings_store_tracks_settings_and_the_current_account() {
    let doubles = Doubles::default();
    let ports = doubles.ports();
    let account = account();
    let settings = Settings::default_for(account.clone());
    let store = &ports.settings_store;
    store.save(&settings).await.unwrap();
    assert_eq!(store.load(&account).await, Ok(Some(settings.clone())));
    store.save_current_account(Some(&account)).await.unwrap();
    assert_eq!(
        store.load_current_account().await,
        Ok(Some(account.clone()))
    );
    store.save_current_account(None).await.unwrap();
    assert_eq!(store.load_current_account().await, Ok(None));
    assert_eq!(
        doubles.settings_store.calls.get(),
        [
            SettingsStoreCall::Save(Box::new(settings)),
            SettingsStoreCall::Load(account.clone()),
            SettingsStoreCall::SaveCurrentAccount(Some(account.clone())),
            SettingsStoreCall::LoadCurrentAccount,
            SettingsStoreCall::SaveCurrentAccount(None),
            SettingsStoreCall::LoadCurrentAccount
        ]
    );
}

#[tokio::test]
async fn settings_store_reports_errors_and_preserves_settings_and_the_current_account() {
    let doubles = Doubles::default();
    let ports = doubles.ports();
    let store = &ports.settings_store;
    let fake = &doubles.settings_store;
    let account = account();
    let settings = Settings::default_for(account.clone());
    store.save(&settings).await.unwrap();
    store.save_current_account(Some(&account)).await.unwrap();

    let error = StoreError::Failed("store locked".into());
    let mut replacement = settings.clone();
    replacement.set_launch_at_login(!settings.launch_at_login());
    fake.save.push(Err(error.clone()));
    assert_eq!(store.save(&replacement).await, Err(error.clone()));
    fake.load.push(Err(error.clone()));
    assert_eq!(store.load(&account).await, Err(error.clone()));
    assert_eq!(store.load(&account).await, Ok(Some(settings)));

    fake.save_current_account.push(Err(error.clone()));
    assert_eq!(store.save_current_account(None).await, Err(error.clone()));
    fake.load_current_account.push(Err(error.clone()));
    assert_eq!(store.load_current_account().await, Err(error));
    assert_eq!(store.load_current_account().await, Ok(Some(account)));
}

#[tokio::test]
async fn notifier_tray_and_screens_record_published_values() {
    let doubles = Doubles::default();
    let ports = doubles.ports();
    let account = account();
    let settings = Settings::default_for(account.clone());
    let session = Session::default();
    let locale = Locale::new("en", &session.shipped_locales).unwrap();

    let notification = Notification::new(
        NotificationContent::AbsenceSummary(AbsenceSummary::new(2).unwrap()),
        NotificationIcon::PullRequest,
        NotificationTarget::Panel,
    );
    ports.notifier.send(&notification, &locale).await;
    assert_eq!(
        doubles.notifier.calls.get(),
        [(notification, locale.clone())]
    );

    let tray = TrayState {
        badge: BadgeCount::new(2),
        new_activity: true,
        cannot_fetch: false,
    };
    ports.tray.show(&tray, &locale).await;
    assert_eq!(doubles.tray.calls.get(), [(tray, locale.clone())]);

    let panel = PanelState {
        locale: locale.clone(),
        access: PanelAccess::LoggedIn,
        account: Some(account.clone()),
        avatar_url: None,
        view: View::ForYou,
        query: session.query,
        tree: DisplayTree::new(vec![], None),
        sync: session.sync,
        truncated: false,
    };
    let state = SettingsState {
        locale,
        settings,
        account,
        scope: session.scope,
        shipped_locales: session.shipped_locales,
    };
    ports.screen_events.panel_changed(&panel).await;
    ports.screen_events.settings_changed(&state).await;
    assert_eq!(
        doubles.screen_events.calls.get(),
        [
            ScreenEventsCall::PanelChanged(panel),
            ScreenEventsCall::SettingsChanged(state)
        ]
    );
}

#[tokio::test]
async fn system_languages_persist_until_changed() {
    let doubles = Doubles::default();
    let ports = doubles.ports();
    let languages = &ports.system_languages;
    assert!(languages.preferred().await.is_empty());
    doubles.system_languages.set(vec!["fr".into(), "en".into()]);
    assert_eq!(languages.preferred().await, ["fr", "en"]);
    assert_eq!(languages.preferred().await, ["fr", "en"]);
    doubles.system_languages.set(vec!["en".into()]);
    assert_eq!(languages.preferred().await, ["en"]);
    assert_eq!(doubles.system_languages.calls.get(), [(); 4]);
}

#[tokio::test]
async fn browser_login_item_and_shortcut_record_requests() {
    let doubles = Doubles::default();
    let ports = doubles.ports();
    let login = device_login();
    ports.browser.open(&login.verification).await;
    assert_eq!(doubles.browser.calls.get(), [login.verification]);

    assert_eq!(ports.login_item.set_enabled(true).await, Ok(()));
    let error = SystemError::Failed("permission denied".into());
    doubles.login_item.set_enabled.push(Err(error.clone()));
    assert_eq!(ports.login_item.set_enabled(false).await, Err(error));
    assert_eq!(doubles.login_item.calls.get(), [true, false]);

    doubles
        .panel_shortcut
        .register
        .push(Err(ShortcutError::Clash));
    assert_eq!(
        ports.panel_shortcut.register(None).await,
        Err(ShortcutError::Clash)
    );
    assert_eq!(doubles.panel_shortcut.calls.get(), [None]);
}
