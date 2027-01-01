use crate::{
    fixtures::{GatedSource, fetched, setup, token, token_owner},
    state::AppState,
};
use pr_nudger_application::{
    errors::{SourceError, UpdateCheckError},
    locale,
    ports::LatestVersionSource,
    restore::restore,
    session::Session,
    sync_schedule::NextRun,
    testing::Doubles,
};
use pr_nudger_domain::{
    language::{Locale, ShippedLocales},
    notification::Notification,
    time::Timestamp,
    update::{AppVersion, UpdateState},
};
use std::{sync::Arc, time::Duration};
use tokio::{sync::mpsc, time::sleep};

#[tokio::test(start_paused = true)]
async fn timer_uses_the_restored_account_and_the_clock_port() {
    let (d, first, _pending) = setup();
    first.login_with_token(token()).await.unwrap();
    let (session, _) = restore(
        &d.ports(),
        pr_nudger_domain::language::ShippedLocales::new(vec!["en".into()]).unwrap(),
    )
    .await;
    let locale = locale::current_locale(&d.ports(), &session).await;
    let (state, runs) = AppState::new(d.ports(), session, &locale);
    d.pull_request_source.fetch.push(Ok(fetched(0, vec![])));
    d.pull_request_source
        .fetch
        .push(Ok(fetched(60_000, vec![])));
    let timer = tokio::spawn(crate::sync_loop::run(state.clone(), runs));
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

fn version(text: &str) -> AppVersion {
    AppVersion::parse(text).unwrap()
}

fn update_setup() -> (Doubles, Arc<AppState>, mpsc::UnboundedReceiver<u64>) {
    let d = Doubles::default();
    let mut session = Session::new(ShippedLocales::new(vec!["en".into()]).unwrap());
    session.set_running_version(Some(version("0.2.0")));
    let locale = Locale::new("en", session.shipped_locales()).unwrap();
    let (state, runs) = AppState::new(d.ports(), session, &locale);
    d.authentication.check_token.push(Ok(token_owner()));
    (d, state, runs)
}

async fn tick(d: &Doubles, second: i64) {
    d.clock.set(Timestamp::new(second * 1000));
    sleep(Duration::from_secs(1)).await;
}

async fn start_synced_loop() -> (Doubles, tokio::task::JoinHandle<()>) {
    let (d, state, runs) = setup();
    state.login_with_token(token()).await.unwrap();
    d.pull_request_source.fetch.push(Ok(fetched(0, vec![])));
    let timer = tokio::spawn(super::run(state, runs));
    sleep(Duration::from_millis(100)).await;
    assert_eq!(d.pull_request_source.calls.get().len(), 1);
    (d, timer)
}

#[tokio::test(start_paused = true)]
async fn the_network_returning_starts_a_sync_at_once() {
    let (d, timer) = start_synced_loop().await;
    d.network_probe.set(false);
    tick(&d, 1).await;
    assert_eq!(d.pull_request_source.calls.get().len(), 1);

    d.pull_request_source.fetch.push(Ok(fetched(2_000, vec![])));
    d.network_probe.set(true);
    tick(&d, 2).await;
    assert_eq!(d.pull_request_source.calls.get().len(), 2);
    timer.abort();
}

#[tokio::test(start_paused = true)]
async fn an_offline_tick_starts_no_sync_before_the_interval_ends() {
    let (d, timer) = start_synced_loop().await;
    d.network_probe.set(false);
    for second in 1..60 {
        tick(&d, second).await;
        assert_eq!(
            d.pull_request_source.calls.get().len(),
            1,
            "second {second}"
        );
    }
    timer.abort();
}

#[tokio::test(start_paused = true)]
async fn a_clock_jump_of_more_than_ten_seconds_starts_a_sync() {
    let (d, timer) = start_synced_loop().await;
    tick(&d, 1).await;
    assert_eq!(d.pull_request_source.calls.get().len(), 1);

    d.pull_request_source
        .fetch
        .push(Ok(fetched(12_000, vec![])));
    tick(&d, 12).await;
    assert_eq!(d.pull_request_source.calls.get().len(), 2);
    timer.abort();
}

#[tokio::test(start_paused = true)]
async fn an_offline_tick_starts_no_update_check() {
    let (d, state, runs) = update_setup();
    d.latest_version_source.latest.push(Ok(version("0.3.0")));
    let timer = tokio::spawn(super::run(state, runs));
    sleep(Duration::from_millis(100)).await;

    d.network_probe.set(false);
    for second in [10, 11] {
        tick(&d, second).await;
        assert!(d.latest_version_source.calls.get().is_empty());
    }
    d.network_probe.set(true);
    tick(&d, 12).await;
    assert_eq!(d.latest_version_source.calls.get(), [()]);
    timer.abort();
}

#[tokio::test(start_paused = true)]
async fn the_timer_checks_after_ten_seconds_and_then_once_a_day() {
    let (d, state, runs) = update_setup();
    state.login_with_token(token()).await.unwrap();
    d.pull_request_source
        .fetch
        .push(Err(SourceError::Unavailable));
    for second in [3_610, 86_409] {
        d.pull_request_source
            .fetch
            .push(Ok(fetched(second * 1000, vec![])));
    }
    for _ in 0..2 {
        d.latest_version_source.latest.push(Ok(version("0.3.0")));
    }
    let timer = tokio::spawn(super::run(state.clone(), runs));
    sleep(Duration::from_millis(100)).await;
    tick(&d, 9).await;
    assert!(d.latest_version_source.calls.get().is_empty());
    tick(&d, 10).await;
    assert_eq!(d.latest_version_source.calls.get(), [()]);
    let panel = state.panel().await;
    assert_eq!(panel.update, Some(version("0.3.0")));
    assert_eq!(
        d.notifier.calls.get(),
        [(
            Notification::update_available(version("0.3.0")),
            panel.locale
        )]
    );
    for second in [11, 3_610, 86_409] {
        tick(&d, second).await;
        assert_eq!(d.latest_version_source.calls.get(), [()]);
    }
    tick(&d, 86_410).await;
    assert_eq!(d.latest_version_source.calls.get().len(), 2);
    assert_eq!(d.notifier.calls.get().len(), 1);
    timer.abort();
}

#[tokio::test(start_paused = true)]
async fn the_first_tick_after_login_announces_an_update_found_while_logged_out() {
    let (d, state, runs) = update_setup();
    d.latest_version_source.latest.push(Ok(version("0.3.0")));
    let timer = tokio::spawn(super::run(state.clone(), runs));
    sleep(Duration::from_millis(100)).await;
    tick(&d, 10).await;
    assert_eq!(state.panel().await.update, Some(version("0.3.0")));
    assert!(d.notifier.calls.get().is_empty());
    d.pull_request_source
        .fetch
        .push(Ok(fetched(10_000, vec![])));
    state.login_with_token(token()).await.unwrap();
    assert!(d.notifier.calls.get().is_empty());
    tick(&d, 11).await;
    assert_eq!(d.notifier.calls.get().len(), 1);
    assert_eq!(d.latest_version_source.calls.get(), [()]);
    tick(&d, 12).await;
    assert_eq!(d.notifier.calls.get().len(), 1);
    timer.abort();
}

#[tokio::test(start_paused = true)]
async fn a_failed_check_leaves_the_display_alone_and_retries_in_an_hour() {
    let (d, state, runs) = update_setup();
    state.login_with_token(token()).await.unwrap();
    d.pull_request_source.fetch.push(Ok(fetched(0, vec![])));
    d.pull_request_source
        .fetch
        .push(Ok(fetched(3_609_000, vec![])));
    d.latest_version_source
        .latest
        .push(Err(UpdateCheckError::Offline));
    d.latest_version_source.latest.push(Ok(version("0.3.0")));
    let timer = tokio::spawn(super::run(state.clone(), runs));
    sleep(Duration::from_millis(100)).await;
    let panel = state.panel().await;
    let events = d.screen_events.calls.get();
    let tray = d.tray.calls.get();
    tick(&d, 10).await;
    assert_eq!(d.latest_version_source.calls.get(), [()]);
    assert_eq!(state.panel().await, panel);
    assert_eq!(d.screen_events.calls.get(), events);
    assert_eq!(d.tray.calls.get(), tray);
    tick(&d, 3_609).await;
    assert_eq!(d.latest_version_source.calls.get(), [()]);
    assert!(d.notifier.calls.get().is_empty());
    tick(&d, 3_610).await;
    assert_eq!(d.latest_version_source.calls.get().len(), 2);
    assert_eq!(d.notifier.calls.get().len(), 1);
    timer.abort();
}

#[tokio::test(start_paused = true)]
async fn without_a_running_version_two_days_pass_without_a_check_or_banner() {
    let (d, state, runs) = setup();
    state
        .session()
        .lock()
        .await
        .set_update(UpdateState::new(Some(version("0.3.0")), None));
    let timer = tokio::spawn(super::run(state.clone(), runs));
    sleep(Duration::from_millis(100)).await;
    for second in [10, 3_600, 86_400, 172_800] {
        tick(&d, second).await;
    }
    assert!(d.latest_version_source.calls.get().is_empty());
    assert!(d.notifier.calls.get().is_empty());
    assert_eq!(state.panel().await.update, None);
    timer.abort();
}

#[async_trait::async_trait]
impl LatestVersionSource for GatedSource {
    async fn latest(&self) -> Result<AppVersion, UpdateCheckError> {
        self.started.notify_one();
        self.release.notified().await;
        Ok(version("0.3.0"))
    }
}

#[tokio::test(start_paused = true)]
async fn the_session_is_free_during_the_version_request() {
    let (d, mut state, runs) = update_setup();
    let source = Arc::new(GatedSource::default());
    Arc::get_mut(&mut state)
        .unwrap()
        .ports_mut()
        .latest_version_source = source.clone();
    let timer = tokio::spawn(super::run(state.clone(), runs));
    sleep(Duration::from_millis(100)).await;
    tick(&d, 10).await;
    tokio::time::timeout(Duration::from_secs(1), source.started.notified())
        .await
        .unwrap();
    assert!(state.session().try_lock().is_ok());
    source.release.notify_one();
    tick(&d, 11).await;
    assert_eq!(state.panel().await.update, Some(version("0.3.0")));
    timer.abort();
}
