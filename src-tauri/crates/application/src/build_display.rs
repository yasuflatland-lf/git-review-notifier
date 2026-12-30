use crate::{
    locale::current_locale,
    ports::Ports,
    session::{LoginState, Session},
    view_state::{PanelAccess, PanelState, TrayState},
};
use grn_domain::{
    attention::{self, MutedRepositories},
    display::{self, DisplayInput, DisplayItem, DisplayTree},
    identity::{PullRequestRef, Viewer},
    language::Locale,
    search::SearchQuery,
    settings::{Settings, View},
};
use std::collections::BTreeMap;

fn classified(session: &Session) -> BTreeMap<&PullRequestRef, DisplayItem<'_>> {
    let (Some(settings), Some(tracked)) = (&session.settings, &session.tracked) else {
        return BTreeMap::new();
    };
    let Some(snapshot) = tracked.snapshot() else {
        return BTreeMap::new();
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
            Some((
                reference,
                DisplayItem {
                    pull_request,
                    attention,
                    readiness,
                    has_new_activity: tracked.has_new_activity(reference),
                },
            ))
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
        tracked.has_unmuted_new_activity(muted.unwrap_or(&MutedRepositories::default()))
    });
    TrayState {
        badge: attention::count(classified(session).values().map(|item| &item.attention)),
        new_activity,
        cannot_fetch: session.sync.failure.is_some() || session.account.is_none(),
    }
}

pub async fn publish(ports: &Ports, session: &Session) {
    let locale = current_locale(ports, session).await;
    ports
        .screen_events
        .panel_changed(&panel_state(session, &locale))
        .await;
    ports.tray.show(&tray_state(session), &locale).await;
}

pub async fn set_query(ports: &Ports, session: &mut Session, text: &str) {
    session.query = SearchQuery::parse(text);
    publish(ports, session).await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        session::SyncFailure,
        testing::{
            Doubles, READY, ScreenEventsCall, panel, repository, request, signed_in, with_request,
            with_requests,
        },
    };
    use grn_domain::{
        display::Entry,
        grouping::{PatternKind, PatternRule},
        identity::{Actor, ActorKind, Host, Login},
        language::{LanguagePreference, ShippedLocales},
        merge_readiness::{Blocker, Blockers, MergeReadiness, WaitReason, WaitReasons},
        pull_request::{Comment, CommentId, ReviewId, ReviewOpinion, ReviewVerdict},
        time::Timestamp,
    };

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
                let pr = request(
                    repository(),
                    number,
                    "me",
                    &format!("P-1 Fix retry {number}"),
                );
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
        let pr = request(repository(), 1, "me", "Fix retry");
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
    fn logged_out_panel_shows_login_and_an_empty_for_you_tree() {
        let state = panel(&Session::default());
        assert_eq!(state.access, PanelAccess::Login(LoginState::Idle));
        assert_eq!(state.view, View::ForYou);
        assert!(state.tree.sections().is_empty());
    }

    #[tokio::test]
    async fn search_is_temporary() {
        let doubles = Doubles::default();
        let ports = doubles.ports();
        let mut session = with_request("kai", false);
        set_query(&ports, &mut session, "retry").await;
        assert_eq!(panel(&session).tree.match_count(), Some(1));
        set_query(&ports, &mut session, "missing").await;
        assert_eq!(panel(&session).tree.match_count(), Some(0));
        assert_eq!(doubles.tray.calls.get().last().unwrap().0.badge.count(), 1);
        assert_eq!(doubles.screen_events.calls.get().len(), 2);
        assert!(doubles.settings_store.calls.get().is_empty());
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
}
