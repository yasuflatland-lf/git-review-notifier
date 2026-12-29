use crate::{
    ports::Ports,
    session::{LoginState, Session},
    view_state::{PanelAccess, PanelState, TrayState},
};
use grn_domain::{
    attention,
    display::{self, DisplayInput, DisplayItem, DisplayTree},
    identity::Viewer,
    language::{LanguagePreference, Locale},
    search::SearchQuery,
    settings::{CollapseKey, Settings, View},
};

fn classified(session: &Session) -> Vec<DisplayItem<'_>> {
    let (Some(settings), Some(tracked)) = (&session.settings, &session.tracked) else {
        return Vec::new();
    };
    let Some(snapshot) = tracked.snapshot() else {
        return Vec::new();
    };
    snapshot
        .pull_requests()
        .iter()
        .filter_map(|(reference, pull_request)| {
            let readiness = tracked.readiness().get(reference)?;
            let attention = attention::classify(
                pull_request,
                snapshot.viewer(),
                settings.known_bots(),
                settings.muted_repositories(),
                readiness,
            )?;
            Some(DisplayItem {
                pull_request,
                attention,
                readiness,
                has_new_activity: tracked.has_new_activity(reference),
            })
        })
        .collect()
}

pub fn panel_state(session: &Session, locale: &Locale) -> PanelState {
    build_panel(session, locale, &classified(session))
}

fn build_panel(session: &Session, locale: &Locale, items: &[DisplayItem<'_>]) -> PanelState {
    let access = match &session.login {
        LoginState::Idle if session.account.is_some() => PanelAccess::LoggedIn,
        login => PanelAccess::Login(login.clone()),
    };
    let (view, tree) = match (&session.account, &session.settings) {
        (Some(account), Some(settings)) => {
            let tree = display::build(&DisplayInput {
                items,
                viewer: &Viewer::new(account.clone()),
                bots: settings.known_bots(),
                patterns: settings.patterns(),
                muted: settings.muted_repositories(),
                collapse: settings.collapse_state(),
                view: settings.view(),
                query: &session.query,
            });
            (settings.view(), tree)
        }
        _ => (View::ForYou, DisplayTree::new(Vec::new(), None)),
    };
    PanelState {
        locale: locale.clone(),
        access,
        account: session.account.clone(),
        avatar_url: session.avatar_url.clone(),
        view,
        query: session.query.clone(),
        tree,
        sync: session.sync.clone(),
        truncated: session.truncated,
    }
}

pub fn tray_state(session: &Session) -> TrayState {
    build_tray(session, &classified(session))
}

fn build_tray(session: &Session, items: &[DisplayItem<'_>]) -> TrayState {
    let muted = session.settings.as_ref().map(Settings::muted_repositories);
    let new_activity = session.tracked.as_ref().is_some_and(|tracked| {
        tracked.event_times().keys().any(|reference| {
            tracked.has_new_activity(reference)
                && !muted.is_some_and(|repos| repos.contains(reference))
        })
    });
    TrayState {
        badge: attention::count(items.iter().map(|item| &item.attention)),
        new_activity,
        cannot_fetch: session.sync.failure.is_some() || session.account.is_none(),
    }
}

pub async fn current_locale(ports: &Ports, session: &Session) -> Locale {
    let preference = session
        .settings
        .as_ref()
        .map_or(&LanguagePreference::MatchSystem, Settings::language);
    preference.resolve(
        &ports.system_languages.preferred().await,
        &session.shipped_locales,
    )
}

pub async fn publish(ports: &Ports, session: &Session) {
    let locale = current_locale(ports, session).await;
    let items = classified(session);
    ports
        .screen_events
        .panel_changed(&build_panel(session, &locale, &items))
        .await;
    ports.tray.show(&build_tray(session, &items), &locale).await;
}

async fn update_settings(ports: &Ports, session: &mut Session, change: impl FnOnce(&mut Settings)) {
    if let Some(settings) = &mut session.settings {
        change(settings);
        if let Err(error) = ports.settings_store.save(settings).await {
            eprintln!("Failed to save settings: {error}");
        }
    }
    publish(ports, session).await;
}

pub async fn set_view(ports: &Ports, session: &mut Session, view: View) {
    update_settings(ports, session, |settings| settings.set_view(view)).await;
}

pub async fn set_query(ports: &Ports, session: &mut Session, text: &str) {
    session.query = SearchQuery::parse(text);
    publish(ports, session).await;
}

pub async fn set_collapsed(
    ports: &Ports,
    session: &mut Session,
    key: CollapseKey,
    collapsed: bool,
) {
    update_settings(ports, session, |settings| {
        settings.set_collapsed(key, collapsed)
    })
    .await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        errors::StoreError,
        panel_seen::record_panel_seen,
        session::SyncFailure,
        testing::{Doubles, ScreenEventsCall, SettingsStoreCall, SnapshotStoreCall},
    };
    use grn_domain::{
        attention::{AttentionCategory, ReviewRequestTarget},
        display::{Entry, SectionKey},
        identity::{Account, Actor, ActorKind, Host, Login, PullRequestRef, RepositoryName},
        language::ShippedLocales,
        merge_readiness::MergeReadiness,
        open_target::OpenTarget,
        pull_request::{
            CheckRollup, ConflictState, MergeInputs, MergeState, PullRequestSnapshot, Snapshot,
        },
        time::Timestamp,
        tracking::TrackedPullRequests,
    };

    fn repository() -> RepositoryName {
        RepositoryName::new("acme".into(), "api".into()).unwrap()
    }

    fn signed_in() -> Session {
        let account = Account::new(Host::new("github.com").unwrap(), Login::new("me").unwrap());
        Session {
            settings: Some(Settings::default_for(account.clone())),
            account: Some(account),
            ..Session::default()
        }
    }

    fn with_request(author: &str, event: bool) -> Session {
        let mut session = signed_in();
        let account = session.account.clone().unwrap();
        let reference = PullRequestRef::new(account.host().clone(), repository(), 1).unwrap();
        let now = Timestamp::new(10);
        let request = PullRequestSnapshot::new(
            reference.clone(),
            "Fix retry".into(),
            OpenTarget::new("https://github.com/acme/api/pull/1", account.host()).unwrap(),
            Actor::new(Login::new(author).unwrap(), ActorKind::Human, String::new()),
            false,
            now,
            MergeInputs::new(
                ConflictState::Mergeable,
                MergeState::Clean,
                None,
                CheckRollup::Passing,
            ),
        )
        .with_reviews(vec![ReviewRequestTarget::Me], vec![]);
        let mut tracked = TrackedPullRequests::new(account.clone());
        let ready = MergeReadiness::Ready {
            non_required_check_failed: false,
        };
        tracked.record_sync(
            Snapshot::new(now, Viewer::new(account), vec![request]).unwrap(),
            [(reference.clone(), ready)].into(),
            event.then_some((reference, now)).into_iter().collect(),
        );
        session.tracked = Some(tracked);
        session
    }

    fn panel(session: &Session) -> PanelState {
        panel_state(
            session,
            &Locale::new("en", &session.shipped_locales).unwrap(),
        )
    }

    #[test]
    fn login_and_first_sync_keep_the_query_state() {
        let mut session = signed_in();
        session.query = SearchQuery::parse("retry");
        assert_eq!(panel(&session).tree.match_count(), Some(0));
        session.login = LoginState::Done;
        assert_eq!(panel(&session).access, PanelAccess::Login(LoginState::Done));
        session
            .settings
            .as_mut()
            .unwrap()
            .set_view(View::ByRepository);
        session.account = None;
        session.login = LoginState::Idle;
        let state = panel(&session);
        assert_eq!(state.access, PanelAccess::Login(LoginState::Idle));
        assert_eq!(state.view, View::ForYou);
        assert!(state.tree.sections().is_empty());
    }

    #[tokio::test]
    async fn views_and_collapse_are_saved_but_search_is_temporary() {
        let doubles = Doubles::default();
        let ports = doubles.ports();
        let mut session = with_request("kai", false);
        let state = panel(&session);
        assert_eq!(state.access, PanelAccess::LoggedIn);
        assert_eq!(state.view, View::ForYou);
        assert_eq!(
            state.tree.sections()[0].key(),
            &SectionKey::Category(AttentionCategory::Review)
        );
        set_view(&ports, &mut session, View::ByRepository).await;
        let by_repo = session.settings.clone().unwrap();
        assert_eq!(by_repo.view(), View::ByRepository);
        let key = SectionKey::Repository(repository());
        assert_eq!(panel(&session).tree.sections()[0].key(), &key);
        set_collapsed(&ports, &mut session, CollapseKey::Section(key), true).await;
        assert!(panel(&session).tree.sections()[0].collapsed());
        set_query(&ports, &mut session, "retry").await;
        assert_eq!(panel(&session).tree.match_count(), Some(1));
        set_query(&ports, &mut session, "missing").await;
        assert_eq!(panel(&session).tree.match_count(), Some(0));
        assert_eq!(doubles.tray.calls.get().last().unwrap().0.badge.count(), 1);
        assert_eq!(doubles.screen_events.calls.get().len(), 4);
        assert_eq!(
            doubles.settings_store.calls.get(),
            [
                SettingsStoreCall::Save(Box::new(by_repo)),
                SettingsStoreCall::Save(Box::new(session.settings.unwrap())),
            ]
        );
    }

    #[test]
    fn tray_states_follow_attention_activity_and_visible_failures() {
        let check = |session: &Session, expected| {
            let state = tray_state(session);
            assert_eq!(
                (state.badge.count(), state.new_activity, state.cannot_fetch),
                expected
            );
        };
        check(&signed_in(), (0, false, false));
        check(&with_request("kai", false), (1, false, false));
        let mut session = with_request("kai", true);
        check(&session, (1, true, false));
        session
            .settings
            .as_mut()
            .unwrap()
            .mute(Host::new("github.com").unwrap(), repository());
        check(&session, (0, false, false));
        session.sync.failure = Some(SyncFailure::GitHubFailing);
        check(&session, (0, false, true));
        assert_eq!(panel(&session).sync, session.sync);
        check(&Session::default(), (0, false, true));
        let uncategorized = with_request("me", true);
        assert!(panel(&uncategorized).tree.sections().is_empty());
        check(&uncategorized, (0, true, false));
    }

    #[tokio::test]
    async fn publish_resolves_one_locale_for_both_surfaces() {
        let doubles = Doubles::default();
        let ports = doubles.ports();
        doubles.system_languages.set(vec!["ja-JP".into()]);
        let mut session = Session::default();
        assert_eq!(current_locale(&ports, &session).await.tag(), "en");
        session.shipped_locales = ShippedLocales::new(vec!["en".into(), "ja".into()]).unwrap();
        let ja = Locale::new("ja", &session.shipped_locales).unwrap();
        publish(&ports, &session).await;
        assert_eq!(
            doubles.screen_events.calls.get(),
            [ScreenEventsCall::PanelChanged(panel_state(&session, &ja))]
        );
        assert_eq!(doubles.tray.calls.get(), [(tray_state(&session), ja)]);
        session.settings = signed_in().settings;
        let en = Locale::new("en", &session.shipped_locales).unwrap();
        session
            .settings
            .as_mut()
            .unwrap()
            .set_language(LanguagePreference::Explicit(en.clone()));
        assert_eq!(current_locale(&ports, &session).await, en);
    }

    #[tokio::test]
    async fn closing_saves_the_time_and_clears_search_and_both_dots() {
        let doubles = Doubles::default();
        let now = Timestamp::new(20);
        doubles.clock.set(now);
        let mut session = with_request("kai", true);
        session.query = SearchQuery::parse("retry");
        let dot = |state: PanelState| matches!(&state.tree.sections()[0].entries()[0], Entry::Row(row) if row.new_activity());
        assert!(dot(panel(&session)));
        record_panel_seen(&doubles.ports(), &mut session).await;
        assert!(session.query.is_empty());
        assert!(!dot(panel(&session)));
        assert!(!doubles.tray.calls.get()[0].0.new_activity);
        let saved = session.tracked.unwrap();
        assert_eq!(saved.panel_closed_at(), Some(now));
        assert_eq!(
            doubles.snapshot_store.calls.get(),
            [SnapshotStoreCall::Save(Box::new(saved))]
        );
    }

    #[tokio::test]
    async fn failed_saves_and_missing_data_still_publish() {
        let doubles = Doubles::default();
        let ports = doubles.ports();
        let mut session = with_request("kai", true);
        doubles
            .settings_store
            .save
            .push(Err(StoreError::Failed("full".into())));
        doubles
            .snapshot_store
            .save
            .push(Err(StoreError::Failed("full".into())));
        set_view(&ports, &mut session, View::ByRepository).await;
        record_panel_seen(&ports, &mut session).await;
        let mut empty = Session {
            query: SearchQuery::parse("retry"),
            ..Session::default()
        };
        set_view(&ports, &mut empty, View::ByRepository).await;
        record_panel_seen(&ports, &mut empty).await;
        assert!(empty.query.is_empty());
        assert_eq!(doubles.settings_store.calls.get().len(), 1);
        assert_eq!(doubles.snapshot_store.calls.get().len(), 1);
        assert_eq!(doubles.screen_events.calls.get().len(), 4);
        assert_eq!(doubles.tray.calls.get().len(), 4);
    }
}
