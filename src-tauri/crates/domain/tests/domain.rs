use grn_domain::{
    activity::AbsenceSummary,
    attention::{Action, Attention, AttentionCategory},
    display::{ActorLine, Emphasis, MarkedText, Row, SectionKey},
    error::ValueError,
    grouping::*,
    identity::*,
    language::*,
    merge_readiness::*,
    open_target::OpenTarget,
    pull_request::*,
    search::SearchQuery,
    settings::*,
    time::Timestamp,
    tracking::TrackedPullRequests,
};
use std::collections::BTreeMap;

fn host() -> Host {
    Host::new("github.com").unwrap()
}

fn login() -> Login {
    Login::new("sora").unwrap()
}

fn account() -> Account {
    Account::new(host(), login())
}

fn repo() -> RepositoryName {
    RepositoryName::new("acme".into(), "platform".into()).unwrap()
}

fn reference(number: u32) -> PullRequestRef {
    PullRequestRef::new(host(), repo(), number).unwrap()
}

fn target() -> OpenTarget {
    OpenTarget::new("https://github.com", &host()).unwrap()
}

fn actor_line(actors: Vec<(Actor, MarkedText)>, action: Action) -> Result<ActorLine, ValueError> {
    ActorLine::new(actors, action, None, 0, None, Timestamp::new(0), target())
}

fn shipped_locales(tags: &[&str]) -> ShippedLocales {
    ShippedLocales::new(tags.iter().map(|&tag| tag.into()).collect()).unwrap()
}

fn collapse_key() -> CollapseKey {
    CollapseKey::Section(SectionKey::Category(AttentionCategory::Review))
}

fn request(number: u32) -> PullRequestSnapshot {
    PullRequestSnapshot::new(
        reference(number),
        "Title".into(),
        target(),
        Actor::new(login(), ActorKind::Human, String::new()),
        false,
        Timestamp::new(1),
        MergeInputs::new(
            ConflictState::Unknown,
            MergeState::Unknown,
            None,
            CheckRollup::None,
        ),
    )
}

fn snapshot(numbers: &[u32]) -> Snapshot {
    Snapshot::new(
        Timestamp::new(10),
        Viewer::new(account()),
        numbers.iter().copied().map(request).collect(),
    )
    .unwrap()
}

#[test]
fn rejects_empty_host() {
    assert_eq!(Host::new(""), Err(ValueError::EmptyHost));
}

#[test]
fn rejects_unsupported_host() {
    assert_eq!(Host::new("example.org"), Err(ValueError::UnsupportedHost));
}

#[test]
fn rejects_empty_login() {
    assert_eq!(Login::new(""), Err(ValueError::EmptyLogin));
}

#[test]
fn rejects_empty_owner() {
    assert_eq!(
        RepositoryName::new("".into(), "platform".into()),
        Err(ValueError::EmptyOwner)
    );
}

#[test]
fn rejects_empty_repository_name() {
    assert_eq!(
        RepositoryName::new("acme".into(), "".into()),
        Err(ValueError::EmptyRepositoryName)
    );
}

#[test]
fn rejects_zero_pull_request_number() {
    assert_eq!(
        PullRequestRef::new(host(), repo(), 0),
        Err(ValueError::ZeroPullRequestNumber)
    );
}

#[test]
fn rejects_duplicate_bot() {
    assert_eq!(
        KnownBots::new(vec![(login(), true), (login(), false)]),
        Err(ValueError::DuplicateBot)
    );
}

#[test]
fn rejects_counted_team_request() {
    assert_eq!(
        Attention::new(AttentionCategory::TeamRequest, true, false),
        Err(ValueError::CountedTeamRequest)
    );
}

#[test]
fn rejects_counted_muted_repository() {
    assert_eq!(
        Attention::new(AttentionCategory::Review, true, true),
        Err(ValueError::CountedMutedRepository)
    );
}

#[test]
fn rejects_duplicate_repository() {
    assert_eq!(
        MutedRepositories::new(vec![(host(), repo()), (host(), repo())]),
        Err(ValueError::DuplicateRepository)
    );
}

#[test]
fn rejects_empty_blockers() {
    assert_eq!(
        Blockers::new(vec![]).map(MergeReadiness::Blocked),
        Err(ValueError::EmptyBlockers)
    );
}

#[test]
fn rejects_empty_wait_reasons() {
    assert_eq!(
        WaitReasons::new(vec![]).map(MergeReadiness::Waiting),
        Err(ValueError::EmptyWaitReasons)
    );
}

#[test]
fn rejects_empty_failed_checks() {
    assert_eq!(
        FailedChecks::new(vec![]).map(Blocker::FailedChecks),
        Err(ValueError::EmptyFailedChecks)
    );
}

#[test]
fn rejects_empty_check_name() {
    assert_eq!(
        FailedCheck::new("".into(), target()),
        Err(ValueError::EmptyCheckName)
    );
}

#[test]
fn rejects_empty_group_key() {
    assert_eq!(GroupKey::new("".into()), Err(ValueError::EmptyGroupKey));
}

#[test]
fn rejects_zero_position() {
    assert_eq!(Sequence::new(0, None), Err(ValueError::ZeroPosition));
}

#[test]
fn rejects_position_past_length() {
    assert_eq!(
        Sequence::new(5, Some(3)),
        Err(ValueError::PositionPastLength)
    );
}

#[test]
fn rejects_empty_absence_summary() {
    assert_eq!(AbsenceSummary::new(0), Err(ValueError::EmptyAbsenceSummary));
}

#[test]
fn rejects_duplicate_pull_request() {
    assert_eq!(
        Snapshot::new(
            Timestamp::new(0),
            Viewer::new(account()),
            vec![request(1), request(1)]
        ),
        Err(ValueError::DuplicatePullRequest)
    );
}

#[test]
fn rejects_empty_shipped_locales() {
    assert_eq!(
        ShippedLocales::new(vec![]),
        Err(ValueError::EmptyShippedLocales)
    );
}

#[test]
fn rejects_missing_english() {
    assert_eq!(
        ShippedLocales::new(vec!["ja".into()]),
        Err(ValueError::MissingEnglish)
    );
}

#[test]
fn rejects_unshipped_locale() {
    assert_eq!(
        Locale::new("fr", &shipped_locales(&["en"])),
        Err(ValueError::UnshippedLocale)
    );
}

#[test]
fn shortcut_equality_ignores_modifier_order_and_repetition() {
    use Modifier::{Control, Shift};

    let shortcut = Shortcut::new(vec![Control, Shift], "K".into()).unwrap();
    let reordered = Shortcut::new(vec![Shift, Control, Control], "K".into()).unwrap();
    assert_eq!(shortcut, reordered);
}

#[test]
fn rejects_missing_modifier() {
    assert_eq!(
        Shortcut::new(vec![], "K".into()),
        Err(ValueError::MissingModifier)
    );
}

#[test]
fn rejects_missing_key() {
    assert_eq!(
        Shortcut::new(vec![Modifier::Control], "".into()),
        Err(ValueError::MissingKey)
    );
}

#[test]
fn rejects_duplicate_collapse_key() {
    assert_eq!(
        CollapseState::new(vec![collapse_key(), collapse_key()]),
        Err(ValueError::DuplicateCollapseKey)
    );
}

#[test]
fn failing_rollup_requires_a_check() {
    assert_eq!(
        FailedChecks::new(vec![]).map(CheckRollup::Failing),
        Err(ValueError::EmptyFailedChecks)
    );
}

fn group_row() -> Row {
    let text = MarkedText::new("Title".into(), vec![]).unwrap();
    Row::new(
        reference(1),
        text.clone(),
        text,
        Emphasis::Normal,
        false,
        false,
        target(),
    )
}

#[test]
fn group_rejects_duplicate_pull_requests() {
    let key = GroupKey::new("A1".into()).unwrap();
    let row = group_row();
    assert_eq!(
        Group::new(key, None, vec![row.clone(), row], false),
        Err(ValueError::DuplicatePullRequest)
    );
}

#[test]
fn group_requires_two_rows() {
    let key = GroupKey::new("A1".into()).unwrap();
    for rows in [vec![], vec![group_row()]] {
        assert_eq!(
            Group::new(key.clone(), None, rows, false),
            Err(ValueError::GroupTooSmall)
        );
    }
}

#[test]
fn ranges_must_slice_the_text() {
    for range in [0..1, 0..3] {
        assert_eq!(
            MarkedText::new("\u{e9}".into(), vec![range]),
            Err(ValueError::InvalidTextRange)
        );
    }
}

#[test]
fn parses_only_nonempty_lowercase_words() {
    for (input, expected) in [
        ("", vec![]),
        (" \t\n", vec![]),
        ("AB", vec!["ab"]),
        (" A \tB\n c ", vec!["a", "b", "c"]),
        ("A\u{3000}\u{c9}", vec!["a", "\u{e9}"]),
    ] {
        let query = SearchQuery::parse(input);
        assert_eq!(query.words(), expected, "{input:?}");
        assert_eq!(query.is_empty(), expected.is_empty());
    }
}

#[test]
fn validates_and_normalizes_open_targets() {
    use ValueError::*;
    for (input, expected) in [
        ("https://GitHub.com:443", Ok("https://github.com/")),
        (
            "https://github.com/a/../b?q=1#c",
            Ok("https://github.com/b?q=1#c"),
        ),
        ("http://github.com", Err(InsecureScheme)),
        ("https://example.org", Err(HostMismatch)),
        ("https://api.github.com", Err(HostMismatch)),
        ("https://github.com@example.org", Err(HostMismatch)),
        ("https://github.com.evil.org", Err(HostMismatch)),
        ("https://evilgithub.com", Err(HostMismatch)),
        ("https://name@github.com", Err(UrlCredentials)),
        ("https://:secret@github.com", Err(UrlCredentials)),
        ("https://github.com:8443", Err(UnexpectedPort)),
        ("bad url", Err(InvalidUrl)),
        ("", Err(InvalidUrl)),
    ] {
        assert_eq!(
            OpenTarget::new(input, &host())
                .as_ref()
                .map(OpenTarget::as_str),
            expected.as_ref().copied(),
            "{input}"
        );
    }
}

#[test]
fn resolves_language_in_system_order() {
    let shipped = shipped_locales(&["en", "ja", "pt-BR"]);
    let system = LanguagePreference::MatchSystem;
    let explicit = LanguagePreference::Explicit(Locale::new("ja", &shipped).unwrap());
    for (preference, tags, expected) in [
        (&system, vec![], "en"),
        (&system, vec!["fr"], "en"),
        (&system, vec!["fr", "JA-JP", "en"], "ja"),
        (&system, vec!["PT-pt", "ja"], "pt-BR"),
        (&system, vec!["en-US", "ja"], "en"),
        (&explicit, vec!["en"], "ja"),
    ] {
        let tags = tags.into_iter().map(String::from).collect::<Vec<_>>();
        assert_eq!(preference.resolve(&tags, &shipped).tag(), expected);
    }
}

#[test]
fn patterns_support_edits_moves_and_undo() {
    let mut settings = Settings::default_for(account());
    let blank = PatternRule::new(PatternKind::FillInTemplate, String::new(), true);
    settings.add_pattern(blank.clone());
    settings.edit_pattern(0, "A-{id}".into()).unwrap();
    settings.set_pattern_enabled(0, false).unwrap();
    settings.add_pattern(blank.clone());
    settings.move_pattern(0, 1).unwrap();
    assert_eq!(settings.patterns()[0], blank);
    let deleted = settings.remove_pattern(1).unwrap();
    assert_eq!(deleted.text(), "A-{id}");
    assert!(!deleted.enabled());
    settings.restore_pattern(1, deleted.clone()).unwrap();
    assert_eq!(settings.patterns(), [blank.clone(), deleted]);
    let before = settings.clone();
    assert_eq!(settings.edit_pattern(2, String::new()), None);
    assert_eq!(settings.set_pattern_enabled(2, true), None);
    assert_eq!(settings.move_pattern(2, 0), None);
    assert_eq!(settings.move_pattern(0, 2), None);
    assert_eq!(settings.remove_pattern(2), None);
    assert_eq!(settings.restore_pattern(3, blank), None);
    assert_eq!(settings, before);
}

#[test]
fn moving_a_pattern_preserves_the_order_of_other_patterns() {
    let mut settings = Settings::default_for(account());
    let [a, b, c] = ["A-{id}", "B-{id}", "C-{id}"]
        .map(|text| PatternRule::new(PatternKind::FillInTemplate, text.into(), true));
    for rule in [&a, &b, &c] {
        settings.add_pattern(rule.clone());
    }

    settings.move_pattern(0, 2).unwrap();
    assert_eq!(settings.patterns(), [b.clone(), c.clone(), a.clone()]);
    settings.move_pattern(2, 0).unwrap();
    assert_eq!(settings.patterns(), [a, b, c]);
}

#[test]
fn settings_round_trip_through_public_changes() {
    let mut settings = Settings::default_for(account());
    assert!(settings.patterns().is_empty());
    assert!(settings.launch_at_login());
    assert!(settings.shortcut().is_none());
    assert_eq!(settings.view(), View::ForYou);
    assert_eq!(settings.language(), &LanguagePreference::MatchSystem);
    assert!(settings.collapse_state().keys().is_empty());
    assert!(settings.known_bots().bots().is_empty());
    assert!(settings.muted_repositories().repositories().is_empty());
    settings.add_pattern(PatternRule::new(
        PatternKind::FillInTemplate,
        "A-{id}".into(),
        false,
    ));
    settings.mute(host(), repo());
    settings.record_bot(login());
    assert!(!settings.known_bots().bots()[&login()]);
    settings.set_bot_treatment(&login(), true).unwrap();
    settings.record_bot(login());
    assert!(settings.known_bots().bots()[&login()]);
    settings.set_collapsed(collapse_key(), true);
    settings.set_view(View::ByRepository);
    settings.set_launch_at_login(false);
    settings.set_shortcut(Shortcut::new(vec![Modifier::Alt], "K".into()).unwrap());
    let shipped = shipped_locales(&["en"]);
    settings.set_language(LanguagePreference::Explicit(
        Locale::new("en", &shipped).unwrap(),
    ));
    let mut restored = Settings::default_for(settings.account().clone());
    for rule in settings.patterns() {
        restored.add_pattern(rule.clone());
    }
    for (host, repo) in settings.muted_repositories().repositories() {
        restored.mute(host.clone(), repo.clone());
    }
    for (bot, enabled) in settings.known_bots().bots() {
        restored.record_bot(bot.clone());
        restored.set_bot_treatment(bot, *enabled).unwrap();
    }
    for key in settings.collapse_state().keys() {
        restored.set_collapsed(key.clone(), true);
    }
    restored.set_view(settings.view());
    restored.set_launch_at_login(settings.launch_at_login());
    restored.set_language(settings.language().clone());
    restored.set_shortcut(settings.shortcut().unwrap().clone());
    assert_eq!(restored, settings);
    restored.unmute(host(), repo());
    restored.clear_shortcut();
    restored.set_collapsed(collapse_key(), false);
    assert!(restored.shortcut().is_none());
    assert!(restored.muted_repositories().repositories().is_empty());
    assert!(restored.collapse_state().keys().is_empty());
}

#[test]
fn sync_rejects_another_viewer_without_changing_tracked_pull_requests() {
    let mut tracked = TrackedPullRequests::new(account());
    tracked
        .record_sync(snapshot(&[1]), BTreeMap::new(), BTreeMap::new())
        .unwrap();
    let before = tracked.clone();
    let other = Account::new(host(), Login::new("kai").unwrap());
    let foreign = Snapshot::new(Timestamp::new(20), Viewer::new(other), vec![request(1)]).unwrap();
    let ready = MergeReadiness::Ready {
        non_required_check_failed: false,
    };

    let result = tracked.record_sync(
        foreign,
        BTreeMap::from([(reference(1), ready)]),
        BTreeMap::from([(reference(1), Timestamp::new(15))]),
    );
    assert_eq!(result, Err(ValueError::ViewerMismatch));
    assert_eq!(tracked, before);
}

#[test]
fn sync_preserves_history_only_for_current_requests() {
    let mut tracked = TrackedPullRequests::new(account());
    assert!(tracked.snapshot().is_none());
    let a = reference(1);
    let b = reference(2);
    let ready = MergeReadiness::Ready {
        non_required_check_failed: false,
    };
    let waiting = MergeReadiness::Waiting(WaitReasons::new(vec![WaitReason::Computing]).unwrap());
    let time = Timestamp::new(4);
    tracked
        .record_sync(
            snapshot(&[1, 2]),
            BTreeMap::from([(a.clone(), ready.clone()), (b.clone(), ready.clone())]),
            BTreeMap::from([(a.clone(), time), (b.clone(), time)]),
        )
        .unwrap();
    assert!(tracked.has_new_activity(&a));
    tracked.record_panel_closed(time);
    assert!(!tracked.has_new_activity(&a));
    tracked
        .record_sync(
            snapshot(&[1, 3]),
            BTreeMap::from([(reference(4), ready.clone())]),
            BTreeMap::from([(a.clone(), Timestamp::new(3)), (reference(4), time)]),
        )
        .unwrap();
    assert_eq!(tracked.snapshot(), Some(&snapshot(&[1, 3])));
    assert_eq!(tracked.readiness(), &BTreeMap::from([(a.clone(), ready)]));
    assert_eq!(tracked.event_times(), &BTreeMap::from([(a.clone(), time)]));
    assert!(!tracked.has_new_activity(&reference(3)));
    tracked
        .record_sync(
            snapshot(&[1]),
            BTreeMap::from([(a.clone(), waiting.clone())]),
            BTreeMap::from([(a.clone(), Timestamp::new(5))]),
        )
        .unwrap();
    assert!(tracked.has_new_activity(&a));
    assert_eq!(tracked.readiness()[&a], waiting);
    let mut restored = TrackedPullRequests::new(tracked.account().clone());
    restored
        .record_sync(
            tracked.snapshot().unwrap().clone(),
            tracked.readiness().clone(),
            tracked.event_times().clone(),
        )
        .unwrap();
    restored.record_panel_closed(tracked.panel_closed_at().unwrap());
    assert_eq!(tracked, restored);
    tracked
        .record_sync(snapshot(&[1]), BTreeMap::new(), BTreeMap::new())
        .unwrap();
    assert_eq!(tracked, restored);
}

#[test]
fn actor_line_requires_an_actor() {
    assert_eq!(
        actor_line(vec![], Action::Approved),
        Err(ValueError::EmptyActorLine)
    );
}

#[test]
fn only_approvers_can_share_a_line() {
    let actors = ["sora", "ken"].map(|name| {
        (
            Actor::new(Login::new(name).unwrap(), ActorKind::Human, String::new()),
            MarkedText::new(name.into(), vec![]).unwrap(),
        )
    });
    let line = |action| actor_line(actors.to_vec(), action);
    assert_eq!(
        line(Action::ChangesRequested),
        Err(ValueError::MultipleActorsWithoutApproval)
    );
    assert_eq!(line(Action::Approved).unwrap().actors(), &actors);
}
