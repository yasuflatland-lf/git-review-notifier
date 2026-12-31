use super::*;
use crate::fixtures::{
    GatedSource, account, fetched, review_request, setup, setup_unscripted, token,
};
use grn_application::{
    credentials::{SecretToken, TokenOwner, TokenScope},
    errors::{SourceError, StoreError},
    fetched::Fetched,
    session::{LoginState, SyncFailure},
    testing::{Doubles, ScreenEventsCall},
    view_state::PanelAccess,
};
use grn_domain::{
    identity::{Account, Login},
    notification::NotificationTarget,
    pull_request::Snapshot,
    settings::{AccessScope, Settings},
    time::Timestamp,
};
use std::time::Duration;
use tokio::task::yield_now;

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
async fn login_sync_notify_close_and_log_out() {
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
        PanelAccess::Login(LoginState::Done(1))
    );
    let close = state.panel_closed();
    d.clock.set(Timestamp::new(61_000));
    close.await;
    let panel = state.panel().await;
    assert_eq!(panel.access, PanelAccess::LoggedIn);
    assert_eq!(panel.tree.to_do().len(), 1);
    assert_eq!(state.panel().await, panel);
    {
        let session = state.session.lock().await;
        assert_eq!(
            session.signed_in().unwrap().tracked().panel_closed_at(),
            Some(Timestamp::new(60_000))
        );
    }
    state.log_out().await.unwrap();
    assert_eq!(state.panel().await.account, None);
    assert_eq!(state.next_run(), NextRun::WhenLoggedIn);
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
    let generation = state.sync.generation();
    let attempt = state.login_attempt.current();
    let error = StoreError::Failed("locked".into());
    for _ in 0..3 {
        d.credential_store.delete.push(Err(error.clone()));
    }

    assert_eq!(state.log_out().await, Err(error));
    assert_eq!(state.panel().await.account, Some(account()));
    assert_eq!(state.next_run(), next_run);
    assert_eq!(state.sync.generation(), generation);
    assert_eq!(state.login_attempt.current(), attempt);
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
    assert_eq!(
        session.signed_in().map(|s| s.account().clone()),
        Some(account())
    );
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
    let generation = state.sync.generation();
    let calls = doubles.snapshot_store.calls.get();
    source.release.notify_one();
    task.await.unwrap();

    assert_eq!(state.panel().await.account, None);
    assert_eq!(state.next_run(), NextRun::WhenLoggedIn);
    assert_eq!(state.sync.generation(), generation);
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
    let generation = state.sync.generation();
    source.release.notify_one();
    task.await.unwrap();

    let session = state.session.lock().await;
    let current = session.signed_in().unwrap();
    assert_eq!(current.account(), &other);
    assert_eq!(
        current.tracked(),
        &grn_domain::tracking::TrackedPullRequests::new(other)
    );
    assert!(doubles.notifier.calls.get().is_empty());
    assert_eq!(state.sync.generation(), generation);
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
            .signed_in()
            .unwrap()
            .tracked()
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
        PanelAccess::Login(LoginState::Done(1))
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
        PanelAccess::Login(LoginState::Done(1))
    );
}

#[tokio::test]
async fn startup_only_applies_saved_settings_and_always_publishes() {
    for saved in [false, true] {
        let (d, state, _) = setup_unscripted();
        let mut settings = Settings::default_for(account());
        settings.set_launch_at_login(false);
        {
            let mut session = state.session.lock().await;
            *session = crate::fixtures::restored(session.shipped_locales().clone(), settings);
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
