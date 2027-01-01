use super::LoginStep::{Finished, PollAgainAfter};
use super::*;
use crate::testing::strategies;
use crate::{
    credentials::{DeviceLogin, TokenOwner},
    session::{LoginCode, LoginState, SyncFailure, SyncStatus},
    testing::{
        AuthenticationCall, CredentialStoreCall, Doubles, ScreenEventsCall, SettingsStoreCall,
        SnapshotStoreCall,
        fixtures::{account, credentials, device_login},
        with_request,
    },
    view_state::{PanelAccess, PanelState},
};
use pr_nudger_domain::{
    attention::AttentionCategory,
    display::Entry,
    identity::Login,
    language::{LanguagePreference, Locale, ShippedLocales},
    search::SearchQuery,
    section::SectionKey,
    settings::View,
    time::Timestamp,
    tracking::TrackedPullRequests,
};
use proptest::{prelude::*, sample::select};

async fn start_login(ports: &Ports, session: &mut Session, scope: AccessScope) {
    let host = session.host();
    let code = request_code(ports, &host, scope).await;
    show_code(ports, session, scope, code).await;
}

async fn poll_login(ports: &Ports, session: &mut Session) -> LoginStep {
    let Some(request) = begin_poll(session) else {
        return Finished;
    };
    let response = poll(ports, &request).await;
    finish_poll(ports, session, &request, response).await
}

async fn login_with_token(
    ports: &Ports,
    session: &mut Session,
    token: SecretToken,
) -> Result<(), LoginFailure> {
    let check = begin_token_login(session, token);
    let owner = check_token(ports, &check).await;
    finish_token_login(ports, session, check, owner).await
}

fn owner(scope: TokenScope) -> TokenOwner {
    TokenOwner {
        login: account().login().clone(),
        avatar_url: "https://example.org/avatar".into(),
        scope,
    }
}

fn panels(d: &Doubles) -> Vec<PanelState> {
    panel_states(screen_calls(d))
}

fn panels_after_login(d: &Doubles) -> Vec<PanelState> {
    let mut calls = screen_calls(d);
    assert!(matches!(
        calls.pop(),
        Some(ScreenEventsCall::SettingsChanged(_))
    ));
    panel_states(calls)
}

fn screen_calls(d: &Doubles) -> Vec<ScreenEventsCall> {
    let calls = d.screen_events.calls.get();
    let debug = format!("{calls:?}");
    for secret in ["access-secret", "refresh-secret"] {
        assert!(!debug.contains(secret));
    }
    calls
}

fn panel_states(calls: Vec<ScreenEventsCall>) -> Vec<PanelState> {
    calls
        .into_iter()
        .map(|call| match call {
            ScreenEventsCall::PanelChanged(panel) => panel,
            _ => panic!("unexpected settings update"),
        })
        .collect()
}

async fn start(d: &Doubles) -> Session {
    let mut session = crate::testing::logged_out();
    d.authentication.start_device_login.push(Ok(device_login()));
    start_login(&d.ports(), &mut session, AccessScope::PublicOnly).await;
    session
}

fn signed_in() -> Session {
    let mut session = crate::testing::signed_in_for(
        account(),
        ShippedLocales::new(vec!["en".into(), "fr".into()]).unwrap(),
    );
    let current = session.signed_in_mut().unwrap();
    current.set_truncated(true);
    current.set_query(SearchQuery::parse("review"));
    current.sync_mut().failure = Some(SyncFailure::LoginExpired);
    current.sync_mut().last_success = Some(Timestamp::new(10));
    session
}

#[tokio::test]
async fn permission_choices_use_the_session_host_and_list_the_default_first() {
    let session = crate::testing::logged_out();
    let choices = permission_choices(&Doubles::default().ports(), &session).await;
    assert_eq!(choices.len(), AccessScope::CHOICES.len());
    for (choice, scope) in choices.iter().zip(AccessScope::CHOICES) {
        let name = match scope {
            AccessScope::PrivateIncluded => "scope-private",
            AccessScope::PublicOnly => "scope-public",
        };
        assert_eq!(choice.scope, scope);
        assert_eq!(choice.details.name, name);
        assert_eq!(
            choice.details.token_page.as_str(),
            format!("https://{}/tokens/{name}", session.host().as_str())
        );
    }
}

#[tokio::test]
async fn device_login_checks_the_grant_and_saves_the_account_and_defaults() {
    let d = Doubles::default();
    let mut session = start(&d).await;
    let scope = AccessScope::PublicOnly;
    let host = account().host().clone();
    let viewer = owner(TokenScope::Granted(scope));
    d.authentication
        .poll_device_login
        .push(Ok(LoginPoll::Granted(credentials())));
    d.authentication.check_token.push(Ok(viewer.clone()));
    assert_eq!(poll_login(&d.ports(), &mut session).await, Finished);
    assert_eq!(
        d.authentication.calls.get(),
        [
            AuthenticationCall::StartDeviceLogin(host.clone(), scope),
            AuthenticationCall::PollDeviceLogin(device_login()),
            AuthenticationCall::CheckToken(host, credentials().access_token)
        ]
    );
    let saved = Credentials {
        scope,
        ..credentials()
    };
    assert_eq!(
        d.credential_store.calls.get(),
        [CredentialStoreCall::Save(account(), saved)]
    );
    let settings = Settings::default_for(account());
    assert_eq!(
        d.settings_store.calls.get(),
        [
            SettingsStoreCall::Load(account()),
            SettingsStoreCall::SaveCurrentAccount(Some(account())),
            SettingsStoreCall::Save(Box::new(settings.clone()))
        ]
    );
    assert_eq!(d.login_item.calls.get(), [settings.launch_at_login()]);
    assert_eq!(d.panel_shortcut.calls.get(), [settings.shortcut().cloned()]);
    assert!(matches!(d.screen_events.calls.get().as_slice(),
        [ScreenEventsCall::PanelChanged(_), ScreenEventsCall::PanelChanged(_), ScreenEventsCall::SettingsChanged(state)] if state.settings == settings
    ));
    assert_eq!(
        session.signed_in().map(|s| s.settings().clone()),
        Some(settings)
    );
    assert_eq!(session.signed_in().unwrap().scope(), scope);
    assert_eq!(session.login_state(), LoginState::Done(1));
    assert!(session.pending_login().is_none());
    let states = panels_after_login(&d);
    assert_eq!(states.len(), 2);
    assert_eq!(
        states[0].access,
        PanelAccess::Login(LoginState::ShowingCode(LoginCode::from(&device_login())))
    );
    assert_eq!(states[0].account, None);
    assert_eq!(states[0].locale.tag(), "en");
    assert_eq!(states[1].access, PanelAccess::Login(LoginState::Done(1)));
    assert_eq!(states[1].account, Some(account()));
    assert_eq!(states[1].avatar_url, Some(viewer.avatar_url));
    assert_eq!(states[1].view, View::ForYou);
}

proptest! {
    #![proptest_config(strategies::config())]

    #[test]
    fn polling_follows_the_answers_until_a_terminal_one(
        answers in prop::collection::vec(select(vec![
            Ok(LoginPoll::Pending), Ok(LoginPoll::SlowDown),
            Err(PollLoginError::Offline), Err(PollLoginError::Unavailable),
        ]), 0..=8),
        terminal in prop::option::of(select(vec![
            (PollLoginError::Denied, LoginFailure::Denied),
            (PollLoginError::NotConfigured, LoginFailure::NotConfigured),
        ])),
    ) {
        strategies::runtime().block_on(async {
            let d = Doubles::default();
            let mut session = start(&d).await;
            let mut interval = Duration::from_secs(5);
            assert_eq!(panels(&d).len(), 1);
            for answer in answers {
                if answer == Ok(LoginPoll::SlowDown) {
                    interval += Duration::from_secs(5);
                }
                d.authentication.poll_device_login.push(answer);
                assert_eq!(poll_login(&d.ports(), &mut session).await, PollAgainAfter(interval));
                assert_eq!(session.pending_login().unwrap().code(), &DeviceLogin { interval, ..device_login() });
                assert_eq!(panels(&d).len(), 1);
            }
            if let Some((error, failure)) = terminal {
                d.authentication.poll_device_login.push(Err(error));
                assert_eq!(poll_login(&d.ports(), &mut session).await, Finished);
                let published = panels(&d);
                assert_eq!(published.len(), 2);
                assert_eq!(published[1].access, PanelAccess::Login(LoginState::Failed(failure)));
                assert!(session.pending_login().is_none());
            }
        });
    }
}

#[test]
fn every_start_failure_is_published_as_a_login_failure() {
    strategies::runtime().block_on(async {
        for restart in [false, true] {
            for (error, failure) in [
                (StartLoginError::Offline, LoginFailure::Offline),
                (StartLoginError::Unavailable, LoginFailure::Unavailable),
                (StartLoginError::NotConfigured, LoginFailure::NotConfigured),
            ] {
                let d = Doubles::default();
                if restart {
                    let mut session = start(&d).await;
                    d.clock.set(device_login().expires_at);
                    d.authentication.start_device_login.push(Err(error));
                    assert_eq!(poll_login(&d.ports(), &mut session).await, Finished);
                } else {
                    let mut session = crate::testing::logged_out();
                    d.authentication.start_device_login.push(Err(error));
                    start_login(&d.ports(), &mut session, AccessScope::PublicOnly).await;
                }
                assert_eq!(
                    panels(&d).last().unwrap().access,
                    PanelAccess::Login(LoginState::Failed(failure))
                );
            }
        }
    });
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FailingStep {
    Revoked,
    Offline,
    Unavailable,
    MissingScope,
    LoadSettings,
    SaveCredentials,
    SaveCurrentAccount,
}

impl FailingStep {
    const ALL: [Self; 7] = [
        Self::Revoked,
        Self::Offline,
        Self::Unavailable,
        Self::MissingScope,
        Self::LoadSettings,
        Self::SaveCredentials,
        Self::SaveCurrentAccount,
    ];

    fn script(self, d: &Doubles, account: &Account) -> LoginFailure {
        let scope = AccessScope::PublicOnly;
        let token_owner = |scope| {
            Ok(TokenOwner {
                login: account.login().clone(),
                ..owner(scope)
            })
        };
        let granted = token_owner(TokenScope::Granted(scope));
        let error = StoreError::Failed("full".into());
        let (response, failure) = match self {
            Self::Revoked => (Err(CheckTokenError::Revoked), LoginFailure::Denied),
            Self::Offline => (Err(CheckTokenError::Offline), LoginFailure::Offline),
            Self::Unavailable => (Err(CheckTokenError::Unavailable), LoginFailure::Unavailable),
            Self::MissingScope => (
                token_owner(TokenScope::Missing(scope)),
                LoginFailure::MissingScope(scope),
            ),
            Self::LoadSettings => {
                d.settings_store.load.push(Err(error));
                (granted, LoginFailure::Unavailable)
            }
            Self::SaveCredentials => {
                d.credential_store.save.push(Err(error));
                (granted, LoginFailure::Unavailable)
            }
            Self::SaveCurrentAccount => {
                d.settings_store.save_current_account.push(Err(error));
                (granted, LoginFailure::Unavailable)
            }
        };
        d.authentication.check_token.push(response);
        failure
    }
}

fn assert_no_settings_saved(d: &Doubles) {
    assert!(
        !d.settings_store
            .calls
            .get()
            .iter()
            .any(|call| matches!(call, SettingsStoreCall::Save(_)))
    );
}

#[test]
fn a_failed_token_login_changes_nothing() {
    strategies::runtime().block_on(async {
        let alex = Account::new(account().host().clone(), Login::new("alex").unwrap());
        for previous in [None, Some(account())] {
            for owner in [&account(), &alex] {
                for step in FailingStep::ALL {
                    if step == FailingStep::SaveCurrentAccount && previous.as_ref() == Some(owner) {
                        continue;
                    }
                    let d = Doubles::default();
                    let ports = d.ports();
                    let mut session = if let Some(account) = &previous {
                        ports
                            .credential_store
                            .save(account, &credentials())
                            .await
                            .unwrap();
                        ports
                            .settings_store
                            .save_current_account(Some(account))
                            .await
                            .unwrap();
                        signed_in()
                    } else {
                        crate::testing::logged_out()
                    };
                    let before = session.clone();
                    let failure = step.script(&d, owner);
                    let token = SecretToken::new("new-token".into());
                    assert_eq!(
                        login_with_token(&ports, &mut session, token).await,
                        Err(failure),
                        "{step:?}"
                    );
                    assert_eq!(session, before);
                    assert!(panels(&d).is_empty());
                    assert_no_settings_saved(&d);
                    assert_eq!(
                        ports.settings_store.load_current_account().await.unwrap(),
                        previous
                    );
                    assert_eq!(
                        ports.credential_store.load(&account()).await.unwrap(),
                        previous.as_ref().map(|_| credentials())
                    );
                    assert_eq!(ports.credential_store.load(&alex).await.unwrap(), None);
                    assert!(
                        !d.snapshot_store
                            .calls
                            .get()
                            .iter()
                            .any(|call| matches!(call, SnapshotStoreCall::Delete(_)))
                    );
                    if let Some(account) = &previous {
                        assert!(
                            !d.credential_store
                                .calls
                                .get()
                                .contains(&CredentialStoreCall::Delete(account.clone()))
                        );
                    }
                }
            }
        }
    });
}

#[test]
fn a_failed_device_login_shows_the_failure_and_stores_nothing() {
    strategies::runtime().block_on(async {
        for step in FailingStep::ALL {
            let d = Doubles::default();
            let mut session = start(&d).await;
            d.authentication
                .poll_device_login
                .push(Ok(LoginPoll::Granted(credentials())));
            let failure = step.script(&d, &account());
            assert_eq!(poll_login(&d.ports(), &mut session).await, Finished);
            assert!(session.signed_in().is_none());
            assert_eq!(
                panels(&d).last().unwrap().access,
                PanelAccess::Login(LoginState::Failed(failure)),
                "{step:?}"
            );
            assert_no_settings_saved(&d);
            assert_eq!(
                d.ports().credential_store.load(&account()).await.unwrap(),
                None
            );
        }
    });
}

#[tokio::test]
async fn expiry_restarts_with_the_original_scope_and_new_interval() {
    for local in [true, false] {
        let d = Doubles::default();
        let mut session = start(&d).await;
        assert!(session.signed_in().is_none());
        if local {
            d.clock.set(device_login().expires_at);
        } else {
            d.authentication
                .poll_device_login
                .push(Err(PollLoginError::Expired));
        }
        let next = DeviceLogin {
            user_code: "NEXT-CODE".into(),
            interval: Duration::from_secs(7),
            expires_at: Timestamp::new(1_800_000),
            ..device_login()
        };
        d.authentication.start_device_login.push(Ok(next.clone()));
        assert_eq!(
            poll_login(&d.ports(), &mut session).await,
            PollAgainAfter(next.interval)
        );
        assert!(session.signed_in().is_none());
        let pending = session.pending_login().unwrap();
        assert_eq!(pending.code(), &next);
        assert_eq!(pending.scope(), AccessScope::PublicOnly);
        let calls = d.authentication.calls.get();
        assert_eq!(calls.len(), if local { 2 } else { 3 });
        assert_eq!(
            calls.last(),
            Some(&AuthenticationCall::StartDeviceLogin(
                account().host().clone(),
                AccessScope::PublicOnly
            ))
        );
        assert_eq!(
            panels(&d)[1].access,
            PanelAccess::Login(LoginState::ShowingCode(LoginCode::from(&next)))
        );
    }
}

#[tokio::test]
async fn cancelled_or_denied_login_keeps_the_granted_scope() {
    for cancel in [true, false] {
        let d = Doubles::default();
        let mut session = signed_in();
        d.authentication.start_device_login.push(Ok(device_login()));
        start_login(&d.ports(), &mut session, AccessScope::PublicOnly).await;
        assert_eq!(
            session.signed_in().unwrap().scope(),
            AccessScope::PrivateIncluded
        );
        assert_eq!(
            session.pending_login().unwrap().scope(),
            AccessScope::PublicOnly
        );

        if cancel {
            cancel_login(&d.ports(), &mut session).await;
            assert_eq!(session.login_state(), LoginState::Idle);
        } else {
            d.authentication
                .poll_device_login
                .push(Err(PollLoginError::Denied));
            assert_eq!(poll_login(&d.ports(), &mut session).await, Finished);
            assert_eq!(
                session.login_state(),
                LoginState::Failed(LoginFailure::Denied)
            );
        }
        assert_eq!(
            session.signed_in().unwrap().scope(),
            AccessScope::PrivateIncluded
        );
        assert_eq!(session.pending_login(), None);
    }
}

#[tokio::test]
async fn pasted_token_is_checked_once_and_saved_with_either_granted_scope() {
    for scope in [AccessScope::PrivateIncluded, AccessScope::PublicOnly] {
        let d = Doubles::default();
        let mut session = crate::testing::logged_out();
        d.authentication
            .check_token
            .push(Ok(owner(TokenScope::Granted(scope))));
        let token = credentials().access_token;
        login_with_token(&d.ports(), &mut session, token.clone())
            .await
            .unwrap();
        assert_eq!(
            d.authentication.calls.get(),
            [AuthenticationCall::CheckToken(
                account().host().clone(),
                token.clone()
            )]
        );
        assert_eq!(
            d.credential_store.calls.get(),
            [CredentialStoreCall::Save(
                account(),
                Credentials {
                    access_token: token,
                    refresh_token: None,
                    expires_at: None,
                    method: LoginMethod::PastedToken,
                    scope
                }
            )]
        );
        assert_eq!(session.signed_in().unwrap().scope(), scope);
        assert_eq!(
            panels_after_login(&d)[0].access,
            PanelAccess::Login(LoginState::Done(1))
        );
    }
}

#[tokio::test]
async fn only_a_successful_pasted_token_clears_a_pending_login() {
    let d = Doubles::default();
    let mut session = start(&d).await;
    let before = session.clone();
    d.authentication
        .check_token
        .push(Err(CheckTokenError::Revoked));
    assert_eq!(
        login_with_token(&d.ports(), &mut session, credentials().access_token).await,
        Err(LoginFailure::Denied)
    );
    assert_eq!(session, before);

    d.authentication
        .check_token
        .push(Ok(owner(TokenScope::Granted(AccessScope::PublicOnly))));
    login_with_token(&d.ports(), &mut session, credentials().access_token)
        .await
        .unwrap();
    assert_eq!(session.login_state(), LoginState::Done(1));
    assert_eq!(session.pending_login(), None);
    assert_eq!(poll_login(&d.ports(), &mut session).await, Finished);
}

#[tokio::test]
async fn account_switch_uses_defaults_even_when_saving_them_fails() {
    let d = Doubles::default();
    let mut session = signed_in();
    let other = Account::new(account().host().clone(), Login::new("alex").unwrap());
    d.authentication.check_token.push(Ok(TokenOwner {
        login: other.login().clone(),
        ..owner(TokenScope::Granted(session.signed_in().unwrap().scope()))
    }));
    d.settings_store
        .save
        .push(Err(StoreError::Failed("disk full".into())));

    assert_eq!(
        login_with_token(&d.ports(), &mut session, credentials().access_token).await,
        Ok(())
    );
    assert_eq!(
        session.signed_in().map(|s| s.account().clone()),
        Some(other.clone())
    );
    assert_eq!(
        session.signed_in().map(|s| s.settings().clone()),
        Some(Settings::default_for(other))
    );
}

#[tokio::test]
async fn same_account_keeps_tracking_and_loads_the_saved_view_and_language() {
    let d = Doubles::default();
    let mut session = signed_in();
    let before = session.signed_in().unwrap().clone();
    let mut settings = Settings::default_for(account());
    settings.set_view(View::ByRepository);
    settings.set_language(LanguagePreference::Explicit(
        Locale::new("fr", session.shipped_locales()).unwrap(),
    ));
    d.settings_store.load.push(Ok(Some(settings.clone())));
    d.authentication
        .check_token
        .push(Ok(owner(TokenScope::Granted(before.scope()))));
    login_with_token(&d.ports(), &mut session, credentials().access_token)
        .await
        .unwrap();
    let current = session.signed_in().unwrap();
    assert_eq!(current.settings(), &settings);
    assert_eq!(
        d.settings_store.calls.get(),
        [SettingsStoreCall::Load(account())]
    );
    assert!(matches!(
        d.credential_store.calls.get().as_slice(),
        [CredentialStoreCall::Save(_, _)]
    ));
    assert!(d.snapshot_store.calls.get().is_empty());
    assert_eq!(current.tracked(), before.tracked());
    assert_eq!(current.sync().failure, None);
    assert_eq!(current.sync().last_success, before.sync().last_success);
    let panel = &panels_after_login(&d)[0];
    assert_eq!(panel.locale.tag(), "fr");
    assert_eq!(panel.view, View::ByRepository);
    assert!(panel.truncated);
    assert_eq!(&panel.query, before.query());
}

#[tokio::test]
async fn switching_accounts_drops_previous_tracking_and_sync_state() {
    let d = Doubles::default();
    let mut session = signed_in();
    let other = Login::new("alex").unwrap();
    d.authentication.check_token.push(Ok(TokenOwner {
        login: other.clone(),
        ..owner(TokenScope::Granted(session.signed_in().unwrap().scope()))
    }));
    login_with_token(&d.ports(), &mut session, credentials().access_token)
        .await
        .unwrap();
    let current = session.signed_in().unwrap();
    assert_eq!(
        current.account(),
        &Account::new(account().host().clone(), other)
    );
    assert_eq!(
        d.credential_store.calls.get().last(),
        Some(&CredentialStoreCall::Delete(account()))
    );
    assert_eq!(
        d.snapshot_store.calls.get(),
        [SnapshotStoreCall::Delete(account())]
    );
    assert_eq!(
        current.tracked(),
        &TrackedPullRequests::new(current.account().clone())
    );
    assert!(!current.truncated());
    assert_eq!(current.query(), &SearchQuery::empty());
    assert_eq!(current.sync(), &SyncStatus::default());
}

#[tokio::test]
async fn cancel_returns_to_idle_and_stops_polling() {
    let d = Doubles::default();
    let mut session = start(&d).await;
    cancel_login(&d.ports(), &mut session).await;
    assert_eq!(session.login_state(), LoginState::Idle);
    assert_eq!(poll_login(&d.ports(), &mut session).await, Finished);
    assert_eq!(d.clock.calls.get(), []);
    assert_eq!(d.authentication.calls.get().len(), 1);
    assert_eq!(panels(&d).len(), 2);
    assert_eq!(panels(&d)[1].access, PanelAccess::Login(LoginState::Idle));
}

#[tokio::test]
async fn cancel_keeps_the_done_screen_visible() {
    let d = Doubles::default();
    let mut session = signed_in();
    session.complete_login(
        Settings::default_for(account()),
        AccessScope::PrivateIncluded,
        None,
    );
    cancel_login(&d.ports(), &mut session).await;
    assert_eq!(
        panels(&d)[0].access,
        PanelAccess::Login(LoginState::Done(1))
    );
}

#[tokio::test]
async fn switching_accounts_succeeds_when_deleting_previous_tokens_fails_three_times() {
    let d = Doubles::default();
    let ports = d.ports();
    let mut session = signed_in();
    let other = Account::new(account().host().clone(), Login::new("alex").unwrap());
    ports
        .credential_store
        .save(&account(), &credentials())
        .await
        .unwrap();
    d.authentication.check_token.push(Ok(TokenOwner {
        login: other.login().clone(),
        ..owner(TokenScope::Granted(session.signed_in().unwrap().scope()))
    }));
    for _ in 0..3 {
        d.credential_store
            .delete
            .push(Err(StoreError::Failed("locked".into())));
    }

    assert_eq!(
        login_with_token(&ports, &mut session, credentials().access_token).await,
        Ok(())
    );
    assert_eq!(
        session.signed_in().map(|s| s.account().clone()),
        Some(other.clone())
    );
    assert!(ports.credential_store.load(&other).await.unwrap().is_some());
    assert_eq!(
        d.credential_store
            .calls
            .get()
            .iter()
            .filter(|call| **call == CredentialStoreCall::Delete(account()))
            .count(),
        3
    );
}

#[tokio::test]
async fn cancel_login_publishes_the_tracked_review_request() {
    let d = Doubles::default();
    let mut session = with_request("kai", false);
    crate::login::cancel_login(&d.ports(), &mut session).await;

    let calls = d.screen_events.calls.get();
    let [ScreenEventsCall::PanelChanged(panel)] = calls.as_slice() else {
        panic!("expected one panel update")
    };
    let [section] = panel.tree.to_do() else {
        panic!("expected one section")
    };
    assert_eq!(
        section.key(),
        &SectionKey::Category(AttentionCategory::Review)
    );
    assert!(matches!(section.entries(), [Entry::Row(_)]));
    assert_eq!(d.tray.calls.get()[0].0.badge.count(), 1);
}

#[tokio::test]
async fn a_grant_for_a_cancelled_login_is_discarded() {
    let d = Doubles::default();
    let mut session = start(&d).await;
    let request = begin_poll(&session).unwrap();
    cancel_login(&d.ports(), &mut session).await;
    let before = panels(&d);
    let response = PollResponse::Granted {
        credentials: credentials(),
        owner: Ok(owner(TokenScope::Granted(AccessScope::PublicOnly))),
    };
    assert_eq!(
        finish_poll(&d.ports(), &mut session, &request, response).await,
        Finished
    );
    assert!(session.signed_in().is_none());
    assert_eq!(session.login_state(), LoginState::Idle);
    assert!(d.settings_store.calls.get().is_empty());
    assert!(d.credential_store.calls.get().is_empty());
    assert!(d.snapshot_store.calls.get().is_empty());
    assert_eq!(panels(&d), before);
}

#[tokio::test]
async fn a_response_for_a_replaced_code_is_discarded() {
    let d = Doubles::default();
    let mut session = start(&d).await;
    let request = begin_poll(&session).unwrap();
    let replacement = DeviceLogin {
        device_code: SecretToken::new("replacement".into()),
        ..device_login()
    };
    session.show_code(replacement.clone(), request.scope);
    let before = panels(&d);
    assert_eq!(
        finish_poll(&d.ports(), &mut session, &request, PollResponse::SlowDown).await,
        Finished
    );
    let pending = session.pending_login().unwrap();
    assert_eq!(pending.code(), &replacement);
    assert_eq!(pending.scope(), request.scope);
    assert_eq!(panels(&d), before);
}

#[tokio::test]
async fn poll_checks_the_token_without_a_session() {
    let d = Doubles::default();
    let request = PollRequest {
        host: account().host().clone(),
        code: device_login(),
        scope: AccessScope::PublicOnly,
    };
    let viewer = owner(TokenScope::Granted(request.scope));
    d.authentication
        .poll_device_login
        .push(Ok(LoginPoll::Granted(credentials())));
    d.authentication.check_token.push(Ok(viewer.clone()));
    assert_eq!(
        poll(&d.ports(), &request).await,
        PollResponse::Granted {
            credentials: credentials(),
            owner: Ok(viewer),
        }
    );
    assert_eq!(
        d.authentication.calls.get(),
        [
            AuthenticationCall::PollDeviceLogin(request.code),
            AuthenticationCall::CheckToken(request.host, credentials().access_token),
        ]
    );
}
