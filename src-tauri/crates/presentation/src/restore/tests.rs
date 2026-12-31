use super::restore;
use crate::fixtures;
use grn_application::{
    build_display,
    errors::StoreError,
    locale,
    session::{Session, SyncOutcome},
    sync,
    testing::Doubles,
};
use grn_domain::{
    settings::{AccessScope, Settings},
    time::Timestamp,
    update::{AppVersion, UpdateState},
};

#[tokio::test]
async fn restore_returns_what_a_login_and_a_sync_saved() {
    let (d, state, mut runs) = fixtures::setup();
    let mut settings = Settings::default_for(fixtures::account());
    settings.mute(settings.account().host().clone(), fixtures::repository());
    state.ports.settings_store.save(&settings).await.unwrap();
    state.login_with_token(fixtures::token()).await.unwrap();
    d.clock.set(Timestamp::new(60_000));
    d.pull_request_source.fetch.push(Ok(fixtures::fetched(
        60_000,
        vec![fixtures::review_request()],
    )));
    state.run_sync(runs.try_recv().unwrap()).await;

    let session = state.session.lock().await;
    let (restored, saved) = restore(&state.ports, session.shipped_locales().clone()).await;
    assert!(saved);
    let current = session.signed_in().unwrap();
    let restored = restored.signed_in().unwrap();
    assert_eq!(restored.scope(), AccessScope::PublicOnly);
    assert_eq!(restored.tracked(), current.tracked());
    let snapshot = restored.tracked().snapshot().unwrap();
    assert_eq!(restored.sync().last_success, Some(snapshot.fetched_at()));
    assert_eq!(restored.settings(), current.settings());
    let settings = restored.settings();
    assert_eq!(settings.muted_repositories().repositories().len(), 1);
}

#[tokio::test]
async fn the_first_panel_shows_the_saved_update_with_or_without_an_account() {
    let latest = AppVersion::parse("0.3.0").unwrap();
    let update = UpdateState::new(Some(latest.clone()), Some(latest.clone()));
    for account in [None, Some(fixtures::account())] {
        let d = Doubles::default();
        d.settings_store.load_current_account.push(Ok(account));
        d.update_store.load.push(Ok(Some(update.clone())));
        let ports = d.ports();
        let locales = grn_domain::language::ShippedLocales::new(vec!["en".into()]).unwrap();
        let (mut session, _) = restore(&ports, locales).await;
        assert_eq!(session.update(), &update);
        session.set_running_version(Some(AppVersion::parse("0.2.0").unwrap()));
        let locale = locale::current_locale(&ports, &session).await;
        assert_eq!(
            build_display::panel_state(&session, &locale).update,
            Some(latest.clone())
        );
        assert!(d.latest_version_source.calls.get().is_empty());
    }
}

#[tokio::test]
async fn restore_tolerates_store_errors_without_applying_defaults() {
    let d = Doubles::default();
    let locales = grn_domain::language::ShippedLocales::new(vec!["en".into()]).unwrap();
    let error = StoreError::Failed("read".into());
    d.settings_store
        .load_current_account
        .push(Err(error.clone()));
    assert_eq!(
        restore(&d.ports(), locales.clone()).await,
        (Session::new(locales.clone()), false)
    );
    d.settings_store
        .load_current_account
        .push(Ok(Some(fixtures::account())));
    d.settings_store.load.push(Err(error.clone()));
    d.snapshot_store.load.push(Err(error.clone()));
    d.update_store.load.push(Err(error.clone()));
    d.credential_store.load.push(Err(error));
    let (session, saved) = restore(&d.ports(), locales).await;
    assert!(!saved);
    assert_eq!(session.update(), &UpdateState::default());
    let current = session.signed_in().unwrap();
    assert_eq!(
        current.settings(),
        &Settings::default_for(fixtures::account())
    );
    assert_eq!(
        current.tracked(),
        &grn_domain::tracking::TrackedPullRequests::new(fixtures::account())
    );
}

#[tokio::test]
async fn sync_recovers_scope_after_restore_could_not_read_credentials() {
    let (d, state, _) = fixtures::setup();
    state.login_with_token(fixtures::token()).await.unwrap();
    d.credential_store
        .load
        .push(Err(StoreError::Failed("read".into())));
    let (mut session, _) = restore(
        &state.ports,
        grn_domain::language::ShippedLocales::new(vec!["en".into()]).unwrap(),
    )
    .await;
    d.pull_request_source
        .fetch
        .push(Ok(fixtures::fetched(0, vec![])));
    let reads = d.credential_store.calls.get().len();
    let request = sync::begin(&state.ports, &mut session).await.unwrap();
    let response = sync::fetch(&state.ports, &request).await;
    assert_eq!(
        sync::finish(&state.ports, &mut session, request, response, |_, _| None).await,
        Some(SyncOutcome::Succeeded)
    );
    assert_eq!(
        session.signed_in().unwrap().scope(),
        AccessScope::PublicOnly
    );
    assert_eq!(d.credential_store.calls.get().len(), reads + 1);
}
