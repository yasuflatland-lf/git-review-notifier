use super::restore;
use crate::fixtures;
use grn_application::{
    errors::StoreError,
    session::{Session, SyncOutcome},
    sync,
    testing::Doubles,
};
use grn_domain::{
    settings::{AccessScope, Settings},
    time::Timestamp,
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
    d.credential_store.load.push(Err(error));
    let (session, saved) = restore(&d.ports(), locales).await;
    assert!(!saved);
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
