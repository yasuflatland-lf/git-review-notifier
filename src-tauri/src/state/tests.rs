use super::*;
use crate::{compose::restore, ipc::dto::PatternPreviewDto};
use grn_application::{
    change_language,
    credentials::{
        Credentials, DeviceLogin, LoginMethod, LoginPoll, SecretToken, TokenOwner, TokenScope,
    },
    errors::{SourceError, StoreError},
    fetched::Fetched,
    mute_repository, preview_pattern,
    session::SyncFailure,
    testing::Doubles,
    view_state::PanelAccess,
};
use grn_domain::{
    attention::ReviewRequestTarget,
    identity::{Account, Actor, ActorKind, Host, Login, PullRequestRef, RepositoryName, Viewer},
    language::{LanguagePreference, ShippedLocales},
    notification::NotificationTarget,
    open_target::OpenTarget,
    pull_request::{
        CheckRollup, ConflictState, MergeInputs, MergeState, PullRequestSnapshot, Snapshot,
    },
    settings::AccessScope,
    time::Timestamp,
};
use std::time::Duration;
use tokio::{task::yield_now, time::advance};

fn account() -> Account {
    Account::new(Host::new("github.com").unwrap(), Login::new("me").unwrap())
}

fn repository() -> RepositoryName {
    RepositoryName::new("acme".into(), "api".into()).unwrap()
}

fn fetched(ms: i64, requests: Vec<PullRequestSnapshot>) -> Fetched {
    Fetched {
        snapshot: Snapshot::new(Timestamp::new(ms), Viewer::new(account()), requests).unwrap(),
        truncated: false,
    }
}

fn setup() -> (Doubles, Arc<AppState>, mpsc::UnboundedReceiver<u64>) {
    let doubles = Doubles::default();
    let session = Session {
        shipped_locales: ShippedLocales::new(vec!["en".into(), "ja".into()]).unwrap(),
        ..Session::default()
    };
    let locale = Locale::new("en", &session.shipped_locales).unwrap();
    let (state, runs) = AppState::new(doubles.ports(), session, &locale);
    doubles.authentication.check_token.push(Ok(TokenOwner {
        login: account().login().clone(),
        avatar_url: String::new(),
        scope: TokenScope::Granted(AccessScope::PublicOnly),
    }));
    (doubles, state, runs)
}

fn token() -> SecretToken {
    SecretToken::new("test".into())
}

#[tokio::test]
async fn login_sync_notify_close_change_settings_restore_and_log_out() {
    let (d, state, mut runs) = setup();
    state.trigger(Trigger::Timer);
    state.run_sync(runs.try_recv().unwrap()).await;
    assert_eq!(state.next_run(), NextRun::WhenLoggedIn);
    assert!(state.panel().await.sync.failure.is_none());
    assert!(d.pull_request_source.calls.get().is_empty());

    state.login_with_token(token()).await.unwrap();
    assert_eq!(d.login_item.calls.get().len(), 1);
    assert_eq!(d.panel_shortcut.calls.get().len(), 1);
    d.pull_request_source.fetch.push(Ok(fetched(0, vec![])));
    state.run_sync(runs.try_recv().unwrap()).await;
    assert!(d.notifier.calls.get().is_empty());
    assert_eq!(state.next_run(), NextRun::At(Timestamp::new(60_000)));

    let host = account().host().clone();
    let target = OpenTarget::new("https://github.com/acme/api/pull/1", &host).unwrap();
    let pr = PullRequestSnapshot::new(
        PullRequestRef::new(host, repository(), 1).unwrap(),
        "🚀 OPS-17".into(),
        target.clone(),
        Actor::new(Login::new("kai").unwrap(), ActorKind::Human, String::new()),
        false,
        Timestamp::new(40_000),
        MergeInputs::new(
            ConflictState::Mergeable,
            MergeState::Clean,
            None,
            CheckRollup::Passing,
        ),
    )
    .with_reviews(vec![ReviewRequestTarget::Me], vec![]);
    d.clock.set(Timestamp::new(60_000));
    d.pull_request_source
        .fetch
        .push(Ok(fetched(60_000, vec![pr])));
    state.trigger(Trigger::Timer);
    state.run_sync(runs.try_recv().unwrap()).await;
    let notifications = d.notifier.calls.get();
    assert_eq!(notifications.len(), 1);
    assert_eq!(
        notifications[0].0.target(),
        &NotificationTarget::Open(target)
    );
    state.trigger(Trigger::PanelOpened);
    assert!(runs.try_recv().is_err());
    assert_eq!(
        state.panel().await.access,
        PanelAccess::Login(LoginState::Done)
    );
    let closed_at = state.ports.clock.now();
    d.clock.set(Timestamp::new(61_000));
    state.panel_closed(closed_at).await;
    let panel = state.panel().await;
    assert_eq!(panel.access, PanelAccess::LoggedIn);
    assert_eq!(panel.tree.sections().len(), 1);
    {
        let mut session = state.session.lock().await;
        assert_eq!(
            session.tracked.as_ref().unwrap().panel_closed_at(),
            Some(Timestamp::new(60_000))
        );
        assert_eq!(state.panel().await, panel);
        let source = "OPS-{id}";
        let preview =
            PatternPreviewDto::new(source, preview_pattern::preview(&session, source), &session)
                .ok()
                .unwrap();
        let json = serde_json::json!(preview);
        assert_eq!(
            json["outcome"]["groups"][0]["members"][0]["title"]["ranges"][0],
            serde_json::json!({"start":3,"end":9})
        );
        mute_repository::set_muted(&state.ports, &mut session, repository(), true).await;
        let ja = Locale::new("ja", &session.shipped_locales).unwrap();
        change_language::set_language(&state.ports, &mut session, LanguagePreference::Explicit(ja))
            .await;
        let (restored, saved) = restore(&state.ports, session.shipped_locales.clone()).await;
        assert!(saved);
        assert_eq!(restored.scope, AccessScope::PublicOnly);
        assert_eq!(restored.tracked, session.tracked);
        assert_eq!(restored.settings, session.settings);
        assert_eq!(
            restored
                .settings
                .unwrap()
                .muted_repositories()
                .repositories()
                .len(),
            1
        );
    }
    assert_eq!(d.tray.calls.get().last().unwrap().1.tag(), "ja");
    state.log_out().await;
    assert_eq!(state.panel().await.account, None);
    assert_eq!(state.next_run(), NextRun::WhenLoggedIn);
    assert_eq!(d.tray.calls.get().last().unwrap().1.tag(), "en");
}

#[tokio::test]
async fn restore_tolerates_store_errors_without_applying_defaults() {
    let d = Doubles::default();
    let locales = Session::default().shipped_locales;
    let error = StoreError::Failed("read".into());
    d.settings_store
        .load_current_account
        .push(Err(error.clone()));
    assert_eq!(
        restore(&d.ports(), locales.clone()).await,
        (Session::default(), false)
    );
    d.settings_store
        .load_current_account
        .push(Ok(Some(account())));
    d.settings_store.load.push(Err(error.clone()));
    d.snapshot_store.load.push(Err(error.clone()));
    d.credential_store.load.push(Err(error));
    let (session, saved) = restore(&d.ports(), locales).await;
    assert!(!saved);
    assert_eq!(session.settings, Some(Settings::default_for(account())));
    assert!(session.tracked.is_none());
}

#[tokio::test]
async fn simultaneous_triggers_admit_one_sync_while_session_is_busy() {
    let (d, state, mut runs) = setup();
    state.login_with_token(token()).await.unwrap();
    d.pull_request_source.fetch.push(Ok(fetched(0, vec![])));
    let guard = state.session.lock().await;
    let generation = runs.try_recv().unwrap();
    let worker = state.clone();
    let task = tokio::spawn(async move { worker.run_sync(generation).await });
    yield_now().await;
    state.trigger(Trigger::Refresh);
    assert!(runs.try_recv().is_err());
    drop(guard);
    task.await.unwrap();
    assert_eq!(d.pull_request_source.calls.get().len(), 1);
}

#[tokio::test]
async fn failures_are_published_and_a_stale_run_cannot_cross_logout() {
    let (d, state, mut runs) = setup();
    state.login_with_token(token()).await.unwrap();
    for _ in 0..3 {
        d.pull_request_source.fetch.push(Err(SourceError::Offline));
        state.run_sync(runs.try_recv().unwrap()).await;
        state.trigger(Trigger::Refresh);
    }
    assert_eq!(state.panel().await.sync.failure, Some(SyncFailure::Offline));
    assert!(d.tray.calls.get().last().unwrap().0.cannot_fetch);
    state.log_out().await;
    state.run_sync(runs.try_recv().unwrap()).await;
    assert_eq!(state.next_run(), NextRun::WhenLoggedIn);
    assert!(state.panel().await.sync.failure.is_none());
}

fn device(interval: u64) -> DeviceLogin {
    DeviceLogin {
        user_code: "ABCD-EFGH".into(),
        device_code: token(),
        verification: OpenTarget::new("https://github.com/login/device", account().host()).unwrap(),
        expires_at: Timestamp::new(900_000),
        interval: Duration::from_secs(interval),
    }
}

#[tokio::test(start_paused = true)]
async fn replacement_and_cancel_stop_polling() {
    let (d, state, mut runs) = setup();
    for interval in [1, 5] {
        d.authentication
            .start_device_login
            .push(Ok(device(interval)));
        state.start_login(AccessScope::PublicOnly).await;
        yield_now().await;
    }
    advance(Duration::from_secs(2)).await;
    yield_now().await;
    assert_eq!(d.authentication.calls.get().len(), 2);
    state.cancel_login().await;
    advance(Duration::from_secs(60)).await;
    yield_now().await;
    assert_eq!(d.authentication.calls.get().len(), 2);
    assert!(runs.try_recv().is_err());
    assert_eq!(state.session.lock().await.login, LoginState::Idle);
}

#[tokio::test(start_paused = true)]
async fn device_login_observes_backoff_and_triggers_sync() {
    let (d, state, mut runs) = setup();
    d.authentication.start_device_login.push(Ok(device(2)));
    d.authentication
        .poll_device_login
        .push(Ok(LoginPoll::SlowDown));
    d.authentication
        .poll_device_login
        .push(Ok(LoginPoll::Granted(Credentials {
            access_token: token(),
            refresh_token: None,
            expires_at: None,
            scope: AccessScope::PublicOnly,
            method: LoginMethod::DeviceFlow,
        })));
    state.start_login(AccessScope::PublicOnly).await;
    yield_now().await;
    for (seconds, calls) in [(1, 1), (1, 2), (6, 2), (1, 4)] {
        advance(Duration::from_secs(seconds)).await;
        yield_now().await;
        assert_eq!(d.authentication.calls.get().len(), calls);
    }
    assert!(runs.try_recv().is_ok());
    assert_eq!(state.session.lock().await.login, LoginState::Done);
}

#[tokio::test(start_paused = true)]
async fn timer_uses_the_restored_account_and_the_clock_port() {
    let (d, first, _pending) = setup();
    first.login_with_token(token()).await.unwrap();
    let (session, _) = restore(&d.ports(), Session::default().shipped_locales).await;
    let locale = build_display::current_locale(&d.ports(), &session).await;
    let (state, runs) = AppState::new(d.ports(), session, &locale);
    d.pull_request_source.fetch.push(Ok(fetched(0, vec![])));
    d.pull_request_source
        .fetch
        .push(Ok(fetched(60_000, vec![])));
    let timer = tokio::spawn(crate::sync_loop::run(state.clone(), runs, || true));
    // Observe between ticks so assertions never race the timer at a second boundary.
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(d.pull_request_source.calls.get().len(), 1);
    for second in 1..=60 {
        d.clock.set(Timestamp::new(second * 1000));
        tokio::time::sleep(Duration::from_secs(1)).await;
        assert_eq!(
            d.pull_request_source.calls.get().len(),
            if second < 60 { 1 } else { 2 }
        );
    }
    assert_eq!(state.next_run(), NextRun::At(Timestamp::new(120_000)));
    timer.abort();
}
