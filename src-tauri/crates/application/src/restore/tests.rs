use super::{restore, show_restored};
use crate::{
    build_display,
    errors::StoreError,
    fetched::Fetched,
    locale,
    session::{Session, SyncOutcome},
    sync,
    testing::{
        Doubles, ScreenEventsCall, english, fixtures, panel, repository, signed_in,
        with_review_requests,
    },
};
use pr_nudger_domain::{
    display::Entry,
    grouping::{PatternKind, PatternList, PatternRule, ProgressKind, SeriesProgress},
    settings::Settings,
    update::{AppVersion, UpdateState},
};

#[tokio::test]
async fn restored_groups_show_progress_only_after_a_complete_sync() {
    let saved = with_review_requests(
        "lee",
        false,
        &[(repository(), "P-1 First"), (repository(), "P-1 Second")],
    );
    let current = saved.signed_in().unwrap();
    let mut settings = current.settings().clone();
    let pattern = PatternRule::new(PatternKind::FillInTemplate, "P-{id}".into(), true);
    settings.set_patterns(PatternList::new(vec![pattern]).unwrap());
    let d = Doubles::default();
    d.settings_store
        .load_current_account
        .push(Ok(Some(current.account().clone())));
    d.settings_store.load.push(Ok(Some(settings)));
    d.snapshot_store
        .load
        .push(Ok(Some(current.tracked().clone())));
    let ports = d.ports();
    let (mut session, _) = restore(&ports, english()).await;
    let progress = |session: &Session| {
        let state = panel(session);
        assert!(!state.truncated);
        let [Entry::Group(group)] = state.tree.to_do()[0].entries() else {
            panic!("Expected one group");
        };
        group.progress()
    };
    assert_eq!(progress(&session), None);

    d.credential_store
        .load
        .push(Ok(Some(fixtures::credentials())));
    d.pull_request_source.fetch.push(Ok(Fetched {
        snapshot: saved.snapshot().unwrap().clone(),
        departed: vec![],
        truncated: false,
    }));
    let request = sync::begin(&ports, &mut session).await.unwrap();
    let response = sync::fetch(&ports, &request).await;
    assert_eq!(
        sync::finish(&ports, &mut session, request, response, |_, _| None).await,
        Some(SyncOutcome::Succeeded)
    );
    assert_eq!(
        progress(&session),
        Some(SeriesProgress::new(ProgressKind::Reviewed, 0, 2).unwrap())
    );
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
        let locales = english();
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
    let locales = english();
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
        &pr_nudger_domain::tracking::TrackedPullRequests::new(fixtures::account())
    );
}

#[tokio::test]
async fn show_restored_applies_saved_settings_only_when_they_were_saved() {
    let session = signed_in();
    for saved in [false, true] {
        let d = Doubles::default();
        show_restored(&d.ports(), &session, saved).await;
        assert_eq!(d.login_item.calls.get().len(), usize::from(saved));
        assert!(matches!(
            d.screen_events.calls.get().as_slice(),
            [ScreenEventsCall::PanelChanged(_)]
        ));
    }
}
