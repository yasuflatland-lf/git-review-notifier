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
    session::{LoginState, SyncFailure},
    testing::{Doubles, ScreenEventsCall},
    view_state::PanelAccess,
};
use grn_domain::{
    identity::{Account, Actor, ActorKind, Host, Login, PullRequestRef, RepositoryName, Viewer},
    language::{LanguagePreference, ShippedLocales},
    notification::NotificationTarget,
    open_target::OpenTarget,
    pull_request::{
        CheckRollup, ConflictState, MergeInputs, MergeState, PullRequestSnapshot,
        ReviewRequestTarget, Snapshot,
    },
    settings::{AccessScope, Settings},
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

fn review_request() -> PullRequestSnapshot {
    let host = account().host().clone();
    let target = OpenTarget::new("https://github.com/acme/api/pull/1", &host).unwrap();
    PullRequestSnapshot::new(
        PullRequestRef::new(host, repository(), 1).unwrap(),
        "🚀 OPS-17".into(),
        target,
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
    .with_reviews(vec![ReviewRequestTarget::Me], vec![])
}

fn token() -> SecretToken {
    SecretToken::new("test".into())
}

#[tokio::test]
async fn one_sync_publishes_two_panel_states_and_one_settings_state() {
    let (d, state, mut runs) = setup();
    state.login_with_token(token()).await.unwrap();
    let before = d.screen_events.calls.get().len();
    d.pull_request_source.fetch.push(Ok(fetched(0, vec![])));
    state.run_sync(runs.try_recv().unwrap()).await;
    assert!(matches!(
        &d.screen_events.calls.get()[before..],
        [
            ScreenEventsCall::PanelChanged(_),
            ScreenEventsCall::PanelChanged(_),
            ScreenEventsCall::SettingsChanged(_)
        ]
    ));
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

    let pr = review_request();
    let target = pr.target().clone();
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
    let close = state.panel_closed();
    d.clock.set(Timestamp::new(61_000));
    close.await;
    let panel = state.panel().await;
    assert_eq!(panel.access, PanelAccess::LoggedIn);
    assert_eq!(panel.tree.sections().len(), 1);
    assert_eq!(state.panel().await, panel);
    {
        let mut session = state.session.lock().await;
        assert_eq!(
            session.tracked.as_ref().unwrap().panel_closed_at(),
            Some(Timestamp::new(60_000))
        );
        let source = "OPS-{id}";
        let preview = PatternPreviewDto::from(&preview_pattern::preview(&session, source));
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
        assert_eq!(restored.sync.last_success, Some(Timestamp::new(60_000)));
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
    state.log_out().await.unwrap();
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
    state.log_out().await.unwrap();
    state.run_sync(runs.try_recv().unwrap()).await;
    assert_eq!(state.next_run(), NextRun::WhenLoggedIn);
    assert!(state.panel().await.sync.failure.is_none());
}

#[tokio::test]
async fn failed_logout_keeps_the_account_schedule_and_login_attempt() {
    let (d, state, mut runs) = setup();
    state.login_with_token(token()).await.unwrap();
    d.pull_request_source.fetch.push(Ok(fetched(0, vec![])));
    state.run_sync(runs.try_recv().unwrap()).await;
    let next_run = state.next_run();
    let generation = state.schedule.lock().unwrap().generation;
    let attempt = state.login_attempt.subscribe();
    let error = StoreError::Failed("locked".into());
    for _ in 0..3 {
        d.credential_store.delete.push(Err(error.clone()));
    }

    assert_eq!(state.log_out().await, Err(error));
    assert_eq!(state.panel().await.account, Some(account()));
    assert_eq!(state.next_run(), next_run);
    assert_eq!(state.schedule.lock().unwrap().generation, generation);
    assert!(!attempt.has_changed().unwrap());
}

fn granted() -> LoginPoll {
    LoginPoll::Granted(Credentials {
        access_token: token(),
        refresh_token: None,
        expires_at: None,
        scope: AccessScope::PublicOnly,
        method: LoginMethod::DeviceFlow,
    })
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
    }
    let guard = state.session.lock().await;
    tokio::join!(
        state.start_login(AccessScope::PublicOnly),
        state.start_login(AccessScope::PublicOnly),
        async { drop(guard) },
    );
    yield_now().await;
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
    d.authentication.poll_device_login.push(Ok(granted()));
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
    let locale = locale::current_locale(&d.ports(), &session).await;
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

struct PanickingSource;

#[async_trait::async_trait]
impl grn_application::ports::PullRequestSource for PanickingSource {
    async fn fetch(
        &self,
        _: &Account,
        _: &SecretToken,
        _: Option<&Snapshot>,
    ) -> Result<Fetched, SourceError> {
        panic!("fetch panicked")
    }
}

#[tokio::test]
async fn a_sync_that_panics_does_not_stop_later_syncs() {
    let (_, mut state, mut runs) = setup();
    Arc::get_mut(&mut state).unwrap().ports.pull_request_source = Arc::new(PanickingSource);
    state.login_with_token(token()).await.unwrap();
    let generation = runs.try_recv().unwrap();
    let worker = state.clone();
    let task = tokio::spawn(async move { worker.run_sync(generation).await });
    assert!(task.await.unwrap_err().is_panic());

    state.trigger(Trigger::Refresh);
    assert!(runs.try_recv().is_ok());
    assert_eq!(state.next_run(), NextRun::At(Timestamp::new(60_000)));
}

#[derive(Default)]
struct GatedAuthentication {
    started: tokio::sync::Notify,
    release: tokio::sync::Notify,
}

#[async_trait::async_trait]
impl grn_application::ports::Authentication for GatedAuthentication {
    async fn start_device_login(
        &self,
        _: &Host,
        _: AccessScope,
    ) -> Result<DeviceLogin, grn_application::ports::StartLoginError> {
        unreachable!()
    }

    async fn poll_device_login(
        &self,
        _: &DeviceLogin,
    ) -> Result<LoginPoll, grn_application::ports::PollLoginError> {
        unreachable!()
    }

    async fn check_token(
        &self,
        _: &Host,
        _: &SecretToken,
    ) -> Result<TokenOwner, grn_application::ports::CheckTokenError> {
        self.started.notify_one();
        self.release.notified().await;
        Ok(TokenOwner {
            login: account().login().clone(),
            avatar_url: String::new(),
            scope: TokenScope::Granted(AccessScope::PublicOnly),
        })
    }

    async fn renew(
        &self,
        _: &Host,
        _: &Credentials,
    ) -> Result<Credentials, grn_application::ports::RenewError> {
        unreachable!()
    }
}

#[tokio::test]
async fn the_session_is_free_while_a_token_is_checked() {
    use tokio::time::timeout;

    let (_, mut state, _) = setup();
    let auth = Arc::new(GatedAuthentication::default());
    Arc::get_mut(&mut state).unwrap().ports.authentication = auth.clone();
    let worker = state.clone();
    let task = tokio::spawn(async move { worker.login_with_token(token()).await });
    let limit = Duration::from_secs(1);
    timeout(limit, auth.started.notified()).await.unwrap();
    let session = timeout(limit, state.session.lock()).await.unwrap();
    assert!(session.account.is_none());
    drop(session);
    let panel = timeout(limit, state.panel()).await.unwrap();
    assert_eq!(panel.access, PanelAccess::Login(LoginState::Idle));
    auth.release.notify_one();
    assert_eq!(task.await.unwrap(), Ok(()));
}

#[derive(Default)]
struct GatedSource {
    started: tokio::sync::Notify,
    release: tokio::sync::Notify,
}

#[async_trait::async_trait]
impl grn_application::ports::PullRequestSource for GatedSource {
    async fn fetch(
        &self,
        _: &Account,
        _: &SecretToken,
        previous: Option<&Snapshot>,
    ) -> Result<Fetched, SourceError> {
        if previous.is_none() {
            return Ok(fetched(0, vec![]));
        }
        self.started.notify_one();
        self.release.notified().await;
        Ok(fetched(60_000, vec![review_request()]))
    }
}

struct PendingFetch {
    doubles: Doubles,
    state: Arc<AppState>,
    runs: mpsc::UnboundedReceiver<u64>,
    source: Arc<GatedSource>,
    task: tokio::task::JoinHandle<()>,
}

async fn start_second_fetch() -> PendingFetch {
    let (doubles, mut state, mut runs) = setup();
    let source = Arc::new(GatedSource::default());
    Arc::get_mut(&mut state).unwrap().ports.pull_request_source = source.clone();
    state.login_with_token(token()).await.unwrap();
    state.run_sync(runs.try_recv().unwrap()).await;
    doubles.clock.set(Timestamp::new(60_000));
    state.trigger(Trigger::Refresh);
    let generation = runs.try_recv().unwrap();
    let worker = state.clone();
    let task = tokio::spawn(async move { worker.run_sync(generation).await });
    tokio::time::timeout(Duration::from_secs(1), source.started.notified())
        .await
        .unwrap();
    PendingFetch {
        doubles,
        state,
        runs,
        source,
        task,
    }
}

#[tokio::test]
async fn the_session_is_free_during_a_fetch() {
    let PendingFetch {
        state,
        source,
        task,
        ..
    } = start_second_fetch().await;
    let session = tokio::time::timeout(Duration::from_secs(1), state.session.lock())
        .await
        .unwrap();
    assert_eq!(session.account, Some(account()));
    drop(session);
    let settings = tokio::time::timeout(Duration::from_secs(1), state.settings_state())
        .await
        .unwrap();
    assert!(settings.is_some());
    source.release.notify_one();
    task.await.unwrap();
}

#[tokio::test]
async fn a_fetch_that_ends_after_logout_is_discarded() {
    let PendingFetch {
        doubles,
        state,
        source,
        task,
        ..
    } = start_second_fetch().await;
    tokio::time::timeout(Duration::from_secs(1), state.log_out())
        .await
        .unwrap()
        .unwrap();
    let generation = state.schedule.lock().unwrap().generation;
    let calls = doubles.snapshot_store.calls.get();
    source.release.notify_one();
    task.await.unwrap();

    assert_eq!(state.panel().await.account, None);
    assert_eq!(state.next_run(), NextRun::WhenLoggedIn);
    assert_eq!(state.schedule.lock().unwrap().generation, generation);
    assert!(doubles.notifier.calls.get().is_empty());
    assert_eq!(doubles.snapshot_store.calls.get(), calls);
}

#[tokio::test]
async fn a_fetch_that_ends_after_an_account_change_is_discarded() {
    let PendingFetch {
        doubles,
        state,
        mut runs,
        source,
        task,
    } = start_second_fetch().await;
    let other = Account::new(account().host().clone(), Login::new("other").unwrap());
    doubles.authentication.check_token.push(Ok(TokenOwner {
        login: other.login().clone(),
        avatar_url: String::new(),
        scope: TokenScope::Granted(AccessScope::PublicOnly),
    }));
    let token = SecretToken::new("other-token".into());
    tokio::time::timeout(Duration::from_secs(1), state.login_with_token(token))
        .await
        .unwrap()
        .unwrap();
    let generation = state.schedule.lock().unwrap().generation;
    source.release.notify_one();
    task.await.unwrap();

    let session = state.session.lock().await;
    assert_eq!(session.account, Some(other));
    assert!(session.tracked.is_none());
    assert!(doubles.notifier.calls.get().is_empty());
    assert_eq!(state.schedule.lock().unwrap().generation, generation);
    assert_eq!(runs.try_recv().unwrap(), generation);
    assert!(runs.try_recv().is_err());
}

#[tokio::test]
async fn closing_during_fetch_keeps_later_activity() {
    let (d, mut state, mut runs) = setup();
    let source = Arc::new(GatedSource::default());
    Arc::get_mut(&mut state).unwrap().ports.pull_request_source = source.clone();
    state.login_with_token(token()).await.unwrap();
    state.run_sync(runs.try_recv().unwrap()).await;
    state.trigger(Trigger::Refresh);
    let worker = state.clone();
    let task = tokio::spawn(async move { worker.run_sync(runs.recv().await.unwrap()).await });
    source.started.notified().await;
    d.clock.set(Timestamp::new(30_000));
    let close = state.panel_closed();
    d.clock.set(Timestamp::new(60_000));
    source.release.notify_one();
    task.await.unwrap();
    close.await;
    let session = state.session.lock().await;
    assert!(
        session
            .tracked
            .as_ref()
            .unwrap()
            .has_new_activity(review_request().reference())
    );
    assert!(d.tray.calls.get().last().unwrap().0.new_activity);
    assert_eq!(d.notifier.calls.get().len(), 1);
}

#[tokio::test]
async fn close_preserves_a_login_completed_afterwards() {
    let (_, state, _) = setup();
    let close = state.panel_closed();
    state.login_with_token(token()).await.unwrap();
    close.await;
    assert_eq!(
        state.panel().await.access,
        PanelAccess::Login(LoginState::Done)
    );
}

#[tokio::test]
async fn close_on_a_failed_login_preserves_a_login_completed_afterwards() {
    use grn_application::ports::StartLoginError;

    let (d, state, _) = setup();
    d.authentication
        .start_device_login
        .push(Err(StartLoginError::Unavailable));
    state.start_login(AccessScope::PublicOnly).await;
    let close = state.panel_closed();
    state.login_with_token(token()).await.unwrap();
    close.await;
    assert_eq!(
        state.panel().await.access,
        PanelAccess::Login(LoginState::Done)
    );
}

#[tokio::test]
async fn sync_recovers_scope_after_restore_could_not_read_credentials() {
    let (d, state, _) = setup();
    state.login_with_token(token()).await.unwrap();
    d.credential_store
        .load
        .push(Err(StoreError::Failed("read".into())));
    let (mut session, _) = restore(&state.ports, Session::default().shipped_locales).await;
    d.pull_request_source.fetch.push(Ok(fetched(0, vec![])));
    let reads = d.credential_store.calls.get().len();
    let request = sync::begin(&state.ports, &mut session).await.unwrap();
    let response = sync::fetch(&state.ports, &request).await;
    assert_eq!(
        sync::finish(&state.ports, &mut session, request, response, |_, _| None).await,
        Some(SyncOutcome::Succeeded)
    );
    assert_eq!(session.scope, AccessScope::PublicOnly);
    assert_eq!(d.credential_store.calls.get().len(), reads + 1);
}

#[tokio::test(start_paused = true)]
async fn cancel_and_replacement_stop_a_poll_queued_on_the_session() {
    for replace in [false, true] {
        let (d, state, mut runs) = setup();
        d.authentication.start_device_login.push(Ok(device(1)));
        d.authentication.poll_device_login.push(Ok(granted()));
        state.start_login(AccessScope::PublicOnly).await;
        let guard = state.session.lock().await;
        yield_now().await;
        advance(Duration::from_secs(2)).await;
        yield_now().await;
        if replace {
            d.authentication.start_device_login.push(Ok(device(5)));
            tokio::join!(state.start_login(AccessScope::PublicOnly), async {
                drop(guard)
            });
        } else {
            tokio::join!(state.cancel_login(), async { drop(guard) });
        }
        let session = state.session.lock().await;
        assert!(session.account.is_none());
        if replace {
            assert!(matches!(session.login, LoginState::ShowingCode(_)));
        } else {
            assert_eq!(session.login, LoginState::Idle);
        }
        assert!(runs.try_recv().is_err());
    }
}

#[tokio::test]
async fn startup_only_applies_saved_settings_and_always_publishes() {
    for saved in [false, true] {
        let (d, state, _) = setup();
        let mut settings = Settings::default_for(account());
        settings.set_launch_at_login(false);
        {
            let mut session = state.session.lock().await;
            session.account = Some(account());
            session.settings = Some(settings);
        }
        state.startup(saved).await;
        assert_eq!(
            d.login_item.calls.get(),
            if saved { vec![false] } else { vec![] }
        );
        assert_eq!(d.panel_shortcut.calls.get().len(), usize::from(saved));
        assert_eq!(d.tray.calls.get().len(), 1);
        assert_eq!(d.screen_events.calls.get().len(), 1);
    }
}

#[tokio::test(start_paused = true)]
async fn panel_click_does_not_wait_for_an_open_click() {
    let (d, state, _) = setup();
    let guard = state.session.lock().await;
    let (tx, rx) = mpsc::channel(2);
    let target = OpenTarget::new("https://github.com/", account().host()).unwrap();
    tx.send(NotificationTarget::Open(target.clone()))
        .await
        .unwrap();
    tx.send(NotificationTarget::Panel).await.unwrap();
    drop(tx);
    let mut shown = false;
    tokio::time::timeout(
        Duration::from_secs(1),
        crate::shell_actions::handle_clicks(state.clone(), rx, || shown = true),
    )
    .await
    .unwrap();
    assert!(shown);
    assert!(d.browser.calls.get().is_empty());
    drop(guard);
    yield_now().await;
    assert_eq!(d.browser.calls.get(), vec![target]);
}
