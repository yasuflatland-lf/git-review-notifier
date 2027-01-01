use crate::{
    locale::current_locale,
    ports::Ports,
    session::{LoginState, Session},
    view_state::{PanelAccess, PanelState, TrayState},
};
use pr_nudger_domain::{
    attention::{self, BadgeCount},
    display::{self, DisplayInput, DisplayItem, DisplayTree},
    grouping::series_progress,
    identity::{PullRequestRef, Viewer},
    language::Locale,
    search::SearchQuery,
    settings::View,
};
use std::collections::BTreeMap;

fn display_items(session: &Session) -> BTreeMap<&PullRequestRef, DisplayItem<'_>> {
    let Some(signed_in) = session.signed_in() else {
        return BTreeMap::new();
    };
    let settings = signed_in.settings();
    signed_in
        .tracked()
        .display_items(settings.known_bots(), settings.muted_repositories())
}

fn badge(items: &BTreeMap<&PullRequestRef, DisplayItem<'_>>) -> BadgeCount {
    attention::count(items.values().map(|item| &item.attention))
}

pub fn panel_state(session: &Session, locale: &Locale) -> PanelState {
    panel_from(session, locale, &display_items(session))
}

fn panel_from(
    session: &Session,
    locale: &Locale,
    items: &BTreeMap<&PullRequestRef, DisplayItem<'_>>,
) -> PanelState {
    let signed_in = session.signed_in();
    let access = match session.login_state() {
        LoginState::Idle if signed_in.is_some() => PanelAccess::LoggedIn,
        login => PanelAccess::Login(login),
    };
    let (view, tree) = match signed_in {
        Some(current) => {
            let settings = current.settings();
            let account = current.account();
            let progress = current
                .tracked()
                .snapshot()
                .filter(|_| current.snapshot_complete())
                .map(|snapshot| series_progress(settings.patterns(), snapshot))
                .unwrap_or_default();
            let tree = display::build(&DisplayInput {
                items,
                viewer: &Viewer::new(account.clone()),
                bots: settings.known_bots(),
                patterns: settings.patterns(),
                progress: &progress,
                muted: settings.muted_repositories(),
                collapse: settings.collapse_state(),
                view: settings.view(),
                fading: settings.fading(),
                query: current.query(),
            });
            (settings.view(), tree)
        }
        _ => (View::ForYou, DisplayTree::new(Vec::new(), Vec::new(), None)),
    };
    PanelState {
        locale: locale.clone(),
        dark_appearance: signed_in
            .map(|s| s.settings().dark_appearance())
            .unwrap_or_default(),
        access,
        account: signed_in.map(|s| s.account().clone()),
        avatar_url: signed_in.and_then(|s| s.avatar_url()).map(str::to_owned),
        view,
        query: signed_in.map_or_else(SearchQuery::empty, |s| s.query().clone()),
        badge: badge(items),
        tree,
        sync: signed_in.map(|s| s.sync().clone()).unwrap_or_default(),
        update: session.available_update().cloned(),
        truncated: signed_in.is_some_and(|s| s.truncated()),
    }
}

pub fn tray_state(session: &Session) -> TrayState {
    tray_from(session, &display_items(session))
}

fn tray_from(session: &Session, items: &BTreeMap<&PullRequestRef, DisplayItem<'_>>) -> TrayState {
    let signed_in = session.signed_in();
    let new_activity = signed_in.is_some_and(|current| {
        current
            .tracked()
            .has_unmuted_new_activity(current.settings().muted_repositories())
    });
    TrayState {
        badge: badge(items),
        new_activity,
        cannot_fetch: signed_in.is_none_or(|s| s.sync().failure.is_some()),
    }
}

pub async fn publish(ports: &Ports, session: &Session) {
    let locale = current_locale(ports, session).await;
    let items = display_items(session);
    ports
        .screen_events
        .panel_changed(&panel_from(session, &locale, &items))
        .await;
    ports.tray.show(&tray_from(session, &items), &locale).await;
}

pub async fn set_query(ports: &Ports, session: &mut Session, text: &str) {
    if let Some(signed_in) = session.signed_in_mut() {
        signed_in.set_query(SearchQuery::parse(text));
    }
    publish(ports, session).await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        session::SyncFailure,
        testing::{
            Doubles, READY, ScreenEventsCall, panel, repository, request, signed_in, with_request,
            with_requests, with_review_requests,
        },
    };
    use pr_nudger_domain::{
        display::Entry,
        grouping::{PatternKind, PatternList, PatternRule, ProgressKind, SeriesProgress},
        identity::{Actor, ActorKind, Host, Login},
        language::{LanguagePreference, ShippedLocales},
        merge_readiness::{Blocker, Blockers, MergeReadiness, WaitReason, WaitReasons},
        pull_request::{
            Comment, CommentId, Excerpt, ReviewId, ReviewOpinion, ReviewThread, ReviewVerdict,
            ViewerTookPart,
        },
        time::Timestamp,
        update::{AppVersion, UpdateState},
    };

    #[test]
    fn follow_up_marks_watching_and_the_tray_without_increasing_the_count() {
        let pr = request(repository(), 1, "ken", "Fix");
        let reply = Comment::new(
            CommentId::new("reply".into()),
            pr.author().clone(),
            Timestamp::new(9),
            Excerpt::new("Fixed"),
            pr.target().clone(),
        );
        let pr = pr
            .with_reviews(vec![], vec![])
            .with_comments(vec![ReviewThread::new(reply, ViewerTookPart::Yes)], vec![]);
        let session = with_requests(vec![pr], READY, true);
        let state = panel(&session);
        assert!(state.tree.watching_has_new_activity());
        let [Entry::Row(row)] = state.tree.watching()[0].entries() else {
            panic!()
        };
        assert!(row.new_activity());
        let tray = tray_state(&session);
        assert_eq!(tray.badge.count(), 0);
        assert!(tray.new_activity);
    }

    #[test]
    fn panel_reports_series_progress_only_for_a_complete_snapshot() {
        let mut session = with_review_requests(
            "lee",
            false,
            &[(repository(), "P-1 First"), (repository(), "P-1 Second")],
        );
        let pattern = PatternRule::new(PatternKind::FillInTemplate, "P-{id}".into(), true);
        let current = session.signed_in_mut().unwrap();
        current
            .settings_mut()
            .set_patterns(PatternList::new(vec![pattern]).unwrap());
        current.set_query(SearchQuery::parse("First"));

        let progress = |session: &Session| {
            let state = panel(session);
            let [Entry::Group(group)] = state.tree.to_do()[0].entries() else {
                panic!("Expected one group");
            };
            group.progress()
        };
        assert_eq!(progress(&session), None);
        session.signed_in_mut().unwrap().set_truncated(false);
        assert_eq!(
            progress(&session),
            Some(SeriesProgress::new(ProgressKind::Reviewed, 0, 2).unwrap())
        );
        session.signed_in_mut().unwrap().set_truncated(true);
        assert_eq!(progress(&session), None);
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
                    Excerpt::new("Retry failed"),
                    pr.target().clone(),
                );
                pr.with_comments(vec![], vec![comment])
            })
            .collect();
        let mut session = with_requests(requests, READY, true);
        let settings = session.signed_in_mut().unwrap().settings_mut();
        settings.set_patterns(
            PatternList::new(vec![PatternRule::new(
                PatternKind::FillInTemplate,
                "P-{id}".into(),
                true,
            )])
            .unwrap(),
        );
        settings.mute(Host::new("github.com").unwrap(), repository());
        settings.record_bot(bot.login().clone());
        settings.set_bot_treatment(bot.login(), true).unwrap();

        let state = panel(&session);
        assert!(state.tree.watching_has_new_activity());
        let [Entry::Group(group)] = state.tree.watching()[0].entries() else {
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
            let sections = if badge == 0 {
                state.tree.watching()
            } else {
                state.tree.to_do()
            };
            let Entry::Row(row) = &sections[0].entries()[0] else {
                panic!("Expected an approved row");
            };
            assert_eq!(row.status_line().unwrap().readiness(), &readiness);
            assert_eq!(tray_state(&session).badge.count(), badge);
        }
    }

    #[test]
    fn update_survives_logout_and_disappears_when_running_the_latest_version() {
        let mut session = signed_in();
        assert_eq!(session.update(), &UpdateState::default());
        let latest = AppVersion::parse("0.3.0").unwrap();
        let state = UpdateState::default()
            .with_latest(latest.clone())
            .with_announced(latest.clone());
        session.set_update(state.clone());
        assert_eq!(panel(&session).update, None);
        session.set_running_version(Some(AppVersion::parse("0.2.0").unwrap()));
        session.log_out();
        assert_eq!(session.update(), &state);
        assert_eq!(panel(&session).update.as_ref(), Some(&latest));
        session.set_running_version(Some(latest));
        assert_eq!(panel(&session).update, None);
    }

    #[test]
    fn panel_rows_use_the_saved_fading_setting() {
        use pr_nudger_domain::fading::{FadeDays, Fading};
        let mut session = with_request("lee", false);
        for fading in [Fading::On(FadeDays::MIN), Fading::Off(FadeDays::MIN)] {
            session
                .signed_in_mut()
                .unwrap()
                .settings_mut()
                .set_fading(fading);
            let state = panel(&session);
            let [Entry::Row(row)] = state.tree.to_do()[0].entries() else {
                panic!("Expected one review request");
            };
            assert_eq!(
                row.fades_at(),
                fading.fades_at(row.summary().unwrap().time())
            );
        }
    }

    #[test]
    fn panel_uses_the_viewers_dark_appearance_until_logout() {
        use pr_nudger_domain::appearance::{AppearanceLevel, DarkAppearance};
        let mut session = signed_in();
        let appearance = DarkAppearance::new(
            AppearanceLevel::new(10).unwrap(),
            AppearanceLevel::new(90).unwrap(),
        );
        session
            .signed_in_mut()
            .unwrap()
            .settings_mut()
            .set_dark_appearance(appearance);
        assert_eq!(panel(&session).dark_appearance, appearance);
        session.log_out();
        assert_eq!(panel(&session).dark_appearance, DarkAppearance::default());
    }

    #[test]
    fn logged_out_panel_shows_login_and_an_empty_for_you_tree() {
        let state = panel(&crate::testing::logged_out());
        assert_eq!(state.access, PanelAccess::Login(LoginState::Idle));
        assert_eq!(state.view, View::ForYou);
        assert!(state.tree.to_do().is_empty());
        assert!(state.tree.watching().is_empty());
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
        assert_eq!(panel(&session).badge.count(), 1);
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
            .signed_in_mut()
            .unwrap()
            .settings_mut()
            .mute(Host::new("github.com").unwrap(), repository());
        check(&session, (0, false, false));
        session.signed_in_mut().unwrap().sync_mut().failure = Some(SyncFailure::GitHubFailing);
        check(&session, (0, false, true));
        assert_eq!(panel(&session).sync, *session.signed_in().unwrap().sync());
        check(&crate::testing::logged_out(), (0, false, true));
        let uncategorized = with_request("me", true);
        let tree = panel(&uncategorized).tree;
        assert!(tree.to_do().is_empty() && tree.watching().is_empty());
        check(&uncategorized, (0, true, false));
    }

    #[tokio::test]
    async fn publish_resolves_one_locale_for_both_surfaces() {
        let doubles = Doubles::default();
        let ports = doubles.ports();
        doubles.system_languages.set(vec!["ja-JP".into()]);
        let session = crate::testing::logged_out();
        assert_eq!(current_locale(&ports, &session).await.tag(), "en");
        let mut session =
            Session::new(ShippedLocales::new(vec!["en".into(), "ja".into()]).unwrap());
        let ja = Locale::new("ja", session.shipped_locales()).unwrap();
        publish(&ports, &session).await;
        assert_eq!(
            doubles.screen_events.calls.get(),
            [ScreenEventsCall::PanelChanged(panel_state(&session, &ja))]
        );
        assert_eq!(doubles.tray.calls.get(), [(tray_state(&session), ja)]);
        session = crate::testing::signed_in_with_locales(session.shipped_locales().clone());
        let en = Locale::new("en", session.shipped_locales()).unwrap();
        session
            .signed_in_mut()
            .unwrap()
            .settings_mut()
            .set_language(LanguagePreference::Explicit(en.clone()));
        assert_eq!(current_locale(&ports, &session).await, en);
    }
}
