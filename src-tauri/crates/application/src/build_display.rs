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
    let access = match &session.login {
        LoginState::Idle if session.account.is_some() => PanelAccess::LoggedIn,
        login => PanelAccess::Login(login.clone()),
    };
    let (view, tree) = match (&session.account, &session.settings) {
        (Some(account), Some(settings)) => {
            let tree = display::build(&DisplayInput {
                items: &classified(session),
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
    let muted = session.settings.as_ref().map(Settings::muted_repositories);
    let new_activity = session.tracked.as_ref().is_some_and(|tracked| {
        tracked.event_times().keys().any(|reference| {
            tracked.has_new_activity(reference)
                && !muted.is_some_and(|repos| repos.contains(reference))
        })
    });
    TrayState {
        badge: attention::count(classified(session).iter().map(|item| &item.attention)),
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
    ports
        .screen_events
        .panel_changed(&panel_state(session, &locale))
        .await;
    ports.tray.show(&tray_state(session), &locale).await;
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
    if !session.query.is_empty() {
        publish(ports, session).await;
        return;
    }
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
        session::{LoginCode, LoginFailure, SyncFailure},
        testing::{Doubles, ScreenEventsCall, SettingsStoreCall, SnapshotStoreCall},
    };
    use grn_domain::{
        attention::{AttentionCategory, ReviewRequestTarget},
        display::{Entry, SectionKey},
        grouping::{PatternKind, PatternRule},
        identity::{Account, Actor, ActorKind, Host, Login, PullRequestRef, RepositoryName},
        language::ShippedLocales,
        merge_readiness::{Blocker, Blockers, MergeReadiness, WaitReason, WaitReasons},
        open_target::OpenTarget,
        pull_request::{
            CheckRollup, Comment, CommentId, ConflictState, MergeInputs, MergeState,
            PullRequestSnapshot, ReviewId, ReviewOpinion, ReviewVerdict, Snapshot,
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

    const READY: MergeReadiness = MergeReadiness::Ready {
        non_required_check_failed: false,
    };

    fn request(number: u32, author: &str, title: &str) -> PullRequestSnapshot {
        let host = Host::new("github.com").unwrap();
        PullRequestSnapshot::new(
            PullRequestRef::new(host.clone(), repository(), number).unwrap(),
            title.into(),
            OpenTarget::new(&format!("https://github.com/acme/api/pull/{number}"), &host).unwrap(),
            Actor::new(Login::new(author).unwrap(), ActorKind::Human, String::new()),
            false,
            Timestamp::new(10),
            MergeInputs::new(
                ConflictState::Mergeable,
                MergeState::Clean,
                None,
                CheckRollup::Passing,
            ),
        )
    }

    fn with_request(author: &str, event: bool) -> Session {
        let pr =
            request(1, author, "Fix retry").with_reviews(vec![ReviewRequestTarget::Me], vec![]);
        with_requests(vec![pr], READY, event)
    }

    fn with_requests(
        requests: Vec<PullRequestSnapshot>,
        readiness: MergeReadiness,
        event: bool,
    ) -> Session {
        let mut session = signed_in();
        let account = session.account.clone().unwrap();
        let now = Timestamp::new(10);
        let references = requests.iter().map(|pr| pr.reference().clone());
        let readiness = references.clone().map(|r| (r, readiness.clone())).collect();
        let events = references.filter(|_| event).map(|r| (r, now)).collect();
        let mut tracked = TrackedPullRequests::new(account.clone());
        tracked
            .record_sync(
                Snapshot::new(now, Viewer::new(account), requests).unwrap(),
                readiness,
                events,
            )
            .unwrap();
        session.tracked = Some(tracked);
        session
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
        let [section] = panel.tree.sections() else {
            panic!("expected one section")
        };
        assert_eq!(
            section.key(),
            &SectionKey::Category(AttentionCategory::Review)
        );
        assert!(matches!(section.entries(), [Entry::Row(_)]));
        assert_eq!(d.tray.calls.get()[0].0.badge.count(), 1);
    }

    fn panel(session: &Session) -> PanelState {
        panel_state(
            session,
            &Locale::new("en", &session.shipped_locales).unwrap(),
        )
    }

    fn first_row_shows_dot(session: &Session) -> bool {
        let state = panel(session);
        let first = &state.tree.sections()[0].entries()[0];
        matches!(first, Entry::Row(row) if row.new_activity())
    }

    #[test]
    fn panel_shows_grouped_muted_rows_with_activity_from_an_enabled_bot() {
        let bot = Actor::new(
            Login::new("ci[bot]").unwrap(),
            ActorKind::Bot,
            String::new(),
        );
        let requests = [1, 2]
            .into_iter()
            .map(|number| {
                let pr = request(number, "me", &format!("P-1 Fix retry {number}"));
                let comment = Comment::new(
                    CommentId::new(format!("comment-{number}")),
                    bot.clone(),
                    Timestamp::new(9),
                    "Retry failed".into(),
                    pr.target().clone(),
                );
                pr.with_comments(vec![], vec![comment])
            })
            .collect();
        let mut session = with_requests(requests, READY, true);
        let settings = session.settings.as_mut().unwrap();
        settings.add_pattern(PatternRule::new(
            PatternKind::FillInTemplate,
            "P-{id}".into(),
            true,
        ));
        settings.mute(Host::new("github.com").unwrap(), repository());
        settings.record_bot(bot.login().clone());
        settings.set_bot_treatment(bot.login(), true).unwrap();

        let state = panel(&session);
        let [Entry::Group(group)] = state.tree.sections()[0].entries() else {
            panic!("Expected one group");
        };
        assert_eq!(group.rows().len(), 2);
        for row in group.rows() {
            assert!(row.muted());
            assert!(row.new_activity());
            assert_eq!(row.actor_lines()[0].actors()[0].0, bot);
        }
        let tray = tray_state(&session);
        assert_eq!(tray.badge.count(), 0);
        assert!(!tray.new_activity);
    }

    #[test]
    fn stored_merge_readiness_drives_the_status_line_and_badge() {
        let pr = request(1, "me", "Fix retry");
        let approval = ReviewOpinion::new(
            ReviewId::new("review".into()),
            Actor::new(Login::new("kai").unwrap(), ActorKind::Human, String::new()),
            ReviewVerdict::Approved,
            Timestamp::new(9),
            pr.target().clone(),
        );
        let approved = pr.with_reviews(vec![], vec![approval]);
        let waiting =
            MergeReadiness::Waiting(WaitReasons::new(vec![WaitReason::ChecksRunning]).unwrap());
        let blocked = MergeReadiness::Blocked(Blockers::new(vec![Blocker::Conflict]).unwrap());
        for (readiness, badge) in [(waiting, 0), (blocked, 1), (READY, 1)] {
            let session = with_requests(vec![approved.clone()], readiness.clone(), false);
            let state = panel(&session);
            let Entry::Row(row) = &state.tree.sections()[0].entries()[0] else {
                panic!("Expected an approved row");
            };
            assert_eq!(row.status_line().unwrap().readiness(), &readiness);
            assert_eq!(tray_state(&session).badge.count(), badge);
        }
    }

    #[test]
    fn logging_in_again_shows_the_code_and_any_failure() {
        let mut session = signed_in();
        let code = LoginCode {
            user_code: "ABCD-EFGH".into(),
            verification: OpenTarget::new(
                "https://github.com/login/device",
                session.account.as_ref().unwrap().host(),
            )
            .unwrap(),
            expires_at: Timestamp::new(60),
        };
        for login in [
            LoginState::ShowingCode(code),
            LoginState::Failed(LoginFailure::Denied),
        ] {
            session.login = login.clone();
            assert_eq!(panel(&session).access, PanelAccess::Login(login));
        }
    }

    #[test]
    fn panel_includes_the_account_avatar_query_and_truncation_flag() {
        let mut session = signed_in();
        session.avatar_url = Some("https://github.com/me.png".into());
        session.query = SearchQuery::parse("retry");
        session.truncated = true;
        let state = panel(&session);
        assert_eq!(state.account, session.account);
        assert_eq!(state.avatar_url, session.avatar_url);
        assert_eq!(state.query, session.query);
        assert!(state.truncated);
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
    async fn delayed_panel_close_keeps_dots_for_later_activity() {
        let doubles = Doubles::default();
        let closed_at = Timestamp::new(5);
        doubles.clock.set(closed_at);
        let mut session = with_request("kai", true);
        doubles.clock.set(Timestamp::new(20));
        record_panel_seen(&doubles.ports(), &mut session, closed_at).await;
        assert!(first_row_shows_dot(&session));
        assert!(doubles.tray.calls.get()[0].0.new_activity);
    }

    #[tokio::test]
    async fn search_preserves_the_saved_collapse_state() {
        let doubles = Doubles::default();
        let ports = doubles.ports();
        let mut session = with_request("kai", false);
        let key = CollapseKey::Section(SectionKey::Category(AttentionCategory::Review));
        set_query(&ports, &mut session, "retry").await;
        set_collapsed(&ports, &mut session, key, true).await;
        set_query(&ports, &mut session, "").await;
        assert!(doubles.settings_store.calls.get().is_empty());
        assert!(!panel(&session).tree.sections()[0].collapsed());
        assert_eq!(doubles.screen_events.calls.get().len(), 3);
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
        set_collapsed(
            &ports,
            &mut session,
            CollapseKey::Section(key.clone()),
            true,
        )
        .await;
        assert!(panel(&session).tree.sections()[0].collapsed());
        let collapsed = session.settings.clone().unwrap();
        set_collapsed(&ports, &mut session, CollapseKey::Section(key), false).await;
        assert!(!panel(&session).tree.sections()[0].collapsed());
        set_query(&ports, &mut session, "retry").await;
        assert_eq!(panel(&session).tree.match_count(), Some(1));
        set_query(&ports, &mut session, "missing").await;
        assert_eq!(panel(&session).tree.match_count(), Some(0));
        assert_eq!(doubles.tray.calls.get().last().unwrap().0.badge.count(), 1);
        assert_eq!(doubles.screen_events.calls.get().len(), 5);
        assert_eq!(
            doubles.settings_store.calls.get(),
            [
                SettingsStoreCall::Save(Box::new(by_repo)),
                SettingsStoreCall::Save(Box::new(collapsed)),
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
        let closed_at = Timestamp::new(20);
        let mut session = with_request("kai", true);
        session.query = SearchQuery::parse("retry");
        assert!(first_row_shows_dot(&session));
        record_panel_seen(&doubles.ports(), &mut session, closed_at).await;
        assert!(session.query.is_empty());
        let calls = doubles.screen_events.calls.get();
        let Some(ScreenEventsCall::PanelChanged(state)) = calls.last() else {
            panic!("Expected a panel update");
        };
        assert!(state.query.is_empty());
        assert_eq!(state.tree.match_count(), None);
        assert!(!first_row_shows_dot(&session));
        assert!(!doubles.tray.calls.get()[0].0.new_activity);
        let saved = session.tracked.unwrap();
        assert_eq!(saved.panel_closed_at(), Some(closed_at));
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
        record_panel_seen(&ports, &mut session, Timestamp::new(20)).await;
        let mut empty = Session {
            query: SearchQuery::parse("retry"),
            ..Session::default()
        };
        set_view(&ports, &mut empty, View::ByRepository).await;
        record_panel_seen(&ports, &mut empty, Timestamp::new(20)).await;
        assert!(empty.query.is_empty());
        assert_eq!(doubles.settings_store.calls.get().len(), 1);
        assert_eq!(doubles.snapshot_store.calls.get().len(), 1);
        assert_eq!(doubles.screen_events.calls.get().len(), 4);
        assert_eq!(doubles.tray.calls.get().len(), 4);
    }
}
