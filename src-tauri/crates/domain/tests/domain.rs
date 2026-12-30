mod strategies;

use grn_domain::{
    activity::AbsenceSummary,
    attention::{Action, Attention, AttentionCategory, Counted, Muted, MutedRepositories},
    display::{ActorLine, Collapsed, Emphasis, Group, NewActivity, Row},
    error::ValueError,
    grouping::*,
    identity::*,
    language::*,
    marked_text::MarkedText,
    merge_readiness::*,
    open_target::OpenTarget,
    pull_request::*,
    search::SearchQuery,
    section::SectionKey,
    settings::*,
    time::Timestamp,
    tracking::TrackedPullRequests,
};
use proptest::{
    collection::vec,
    prelude::*,
    sample::{select, subsequence},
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
    request_with(
        reference(number),
        Actor::new(login(), ActorKind::Human, String::new()),
    )
}

fn request_with(reference: PullRequestRef, author: Actor) -> PullRequestSnapshot {
    PullRequestSnapshot::new(
        reference,
        "Title".into(),
        target(),
        author,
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
fn constructors_reject_invalid_values() {
    use ValueError::*;
    for (actual, expected) in [
        (Host::new("").err(), EmptyHost),
        (Host::new("example.org").err(), UnsupportedHost),
        (Login::new("").err(), EmptyLogin),
        (
            RepositoryName::new("".into(), "platform".into()).err(),
            EmptyOwner,
        ),
        (
            RepositoryName::new("acme".into(), "".into()).err(),
            EmptyRepositoryName,
        ),
        (
            PullRequestRef::new(host(), repo(), 0).err(),
            ZeroPullRequestNumber,
        ),
        (
            KnownBots::new(vec![(login(), true), (login(), false)]).err(),
            DuplicateBot,
        ),
        (
            Attention::new(AttentionCategory::TeamRequest, Counted::Yes, Muted::No).err(),
            CountedTeamRequest,
        ),
        (
            Attention::new(AttentionCategory::Review, Counted::Yes, Muted::Yes).err(),
            CountedMutedRepository,
        ),
        (
            MutedRepositories::new(vec![(host(), repo()), (host(), repo())]).err(),
            DuplicateRepository,
        ),
        (Blockers::new(vec![]).err(), EmptyBlockers),
        (WaitReasons::new(vec![]).err(), EmptyWaitReasons),
        (FailedChecks::new(vec![]).err(), EmptyFailedChecks),
        (FailedCheck::new("".into(), target()).err(), EmptyCheckName),
        (GroupKey::new("".into()).err(), EmptyGroupKey),
        (Sequence::new(0, None).err(), ZeroPosition),
        (Sequence::new(5, Some(3)).err(), PositionPastLength),
        (AbsenceSummary::new(0).err(), EmptyAbsenceSummary),
        (
            Snapshot::new(
                Timestamp::new(0),
                Viewer::new(account()),
                vec![request(1), request(1)],
            )
            .err(),
            DuplicatePullRequest,
        ),
        (ShippedLocales::new(vec![]).err(), EmptyShippedLocales),
        (ShippedLocales::new(vec!["ja".into()]).err(), MissingEnglish),
        (
            Locale::new("fr", &shipped_locales(&["en"])).err(),
            UnshippedLocale,
        ),
        (Shortcut::new(vec![], "K".into()).err(), MissingModifier),
        (
            Shortcut::new(vec![Modifier::Control], "".into()).err(),
            MissingKey,
        ),
        (
            CollapseState::new(vec![collapse_key(), collapse_key()]).err(),
            DuplicateCollapseKey,
        ),
        (actor_line(vec![], Action::Approved).err(), EmptyActorLine),
    ] {
        assert_eq!(actual.as_ref(), Some(&expected), "{expected:?}");
    }
}

#[test]
fn adding_twice_keeps_one_entry() {
    let muted = MutedRepositories::default()
        .with(host(), repo())
        .with(host(), repo());
    let collapsed = CollapseState::default()
        .with(collapse_key())
        .with(collapse_key());

    assert_eq!(
        muted,
        MutedRepositories::new(vec![(host(), repo())]).unwrap()
    );
    assert_eq!(collapsed, CollapseState::new(vec![collapse_key()]).unwrap());
}

#[test]
fn removing_an_absent_entry_preserves_the_value() {
    let muted = MutedRepositories::default().with(host(), repo());
    let other = RepositoryName::new("acme".into(), "other".into()).unwrap();
    let collapsed = CollapseState::default().with(collapse_key());
    let other_key = CollapseKey::Section(SectionKey::Repository(other.clone()));

    assert_eq!(muted.clone().without(&host(), &other), muted);
    assert_eq!(collapsed.clone().without(&other_key), collapsed);
}

#[test]
fn with_seen_keeps_an_existing_treatment() {
    let bots = KnownBots::new(vec![(login(), true)]).unwrap();
    assert_eq!(bots.clone().with_seen(login()), bots);
}

#[test]
fn with_treatment_returns_none_for_an_unknown_login() {
    assert_eq!(KnownBots::default().with_treatment(&login(), true), None);
}

#[test]
fn shortcut_equality_ignores_modifier_order_and_repetition() {
    use Modifier::{Control, Shift};

    let shortcut = Shortcut::new(vec![Control, Shift], "K".into()).unwrap();
    let reordered = Shortcut::new(vec![Shift, Control, Control], "K".into()).unwrap();
    assert_eq!(shortcut, reordered);
}

fn group_row() -> Row {
    let text = MarkedText::new("Title".into(), vec![]).unwrap();
    Row::new(
        reference(1),
        text.clone(),
        text,
        Emphasis::Normal,
        NewActivity::No,
        Muted::No,
        target(),
    )
}

#[test]
fn group_rejects_duplicate_pull_requests() {
    let key = GroupKey::new("A1".into()).unwrap();
    let row = group_row();
    assert_eq!(
        Group::new(key, None, vec![row.clone(), row], Collapsed::No),
        Err(ValueError::DuplicatePullRequest)
    );
}

#[test]
fn group_requires_two_rows() {
    let key = GroupKey::new("A1".into()).unwrap();
    for rows in [vec![], vec![group_row()]] {
        assert_eq!(
            Group::new(key.clone(), None, rows, Collapsed::No),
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
fn marked_text_rejects_bad_ranges() {
    use ValueError::{EmptyTextRange, InvalidTextRange, UnorderedTextRanges};

    let one = |range| vec![range];
    for (text, ranges, error) in [
        ("abc", vec![1..2, 0..3], Some(UnorderedTextRanges)),
        ("abc", vec![0..2, 1..3], Some(UnorderedTextRanges)),
        ("abc", vec![0..1, 1..2], Some(UnorderedTextRanges)),
        ("abc", one(1..1), Some(EmptyTextRange)),
        ("abc", one(0..4), Some(InvalidTextRange)),
        ("é", one(0..1), Some(InvalidTextRange)),
        ("abc", vec![0..1, 2..3], None),
    ] {
        let result = MarkedText::new(text.into(), ranges.clone());
        assert_eq!(result.err(), error, "{text:?} {ranges:?}");
    }
}

#[test]
fn joined_shifts_marks_by_byte_length_and_merges_touching_marks() {
    let left = MarkedText::new("é".into(), std::iter::once(0..2).collect()).unwrap();
    let right = MarkedText::new("abc".into(), vec![0..1, 2..3]).unwrap();
    let spaced = left.clone().joined(" / ", right.clone());
    assert_eq!(spaced.text(), "é / abc");
    assert_eq!(spaced.ranges(), [0..2, 5..6, 7..8]);

    let adjacent = left.joined("", right);
    assert_eq!(adjacent.text(), "éabc");
    assert_eq!(adjacent.ranges(), [0..3, 4..5]);
}

#[test]
fn without_pattern_keeps_the_title_when_the_range_cannot_slice_it() {
    let title = MarkedText::new(" é x ".into(), vec![1..3, 4..5]).unwrap();
    for removed in [
        0..usize::MAX,
        2..3,
        1..2,
        std::ops::Range { start: 4, end: 3 },
    ] {
        assert_eq!(title.clone().without_pattern(removed), title);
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
fn default_settings_match_the_specification() {
    let settings = Settings::default_for(account());
    assert!(settings.patterns().is_empty());
    assert!(settings.launch_at_login());
    assert!(settings.shortcut().is_none());
    assert_eq!(settings.view(), View::ForYou);
    assert_eq!(settings.language(), &LanguagePreference::MatchSystem);
    assert!(settings.collapse_state().keys().is_empty());
    assert!(settings.known_bots().bots().is_empty());
    assert!(settings.muted_repositories().repositories().is_empty());
}

#[test]
fn recording_a_known_bot_keeps_its_treatment() {
    let mut settings = Settings::default_for(account());
    settings.record_bot(login());
    assert!(!settings.known_bots().bots()[&login()]);
    settings.set_bot_treatment(&login(), true).unwrap();
    settings.record_bot(login());
    assert!(settings.known_bots().bots()[&login()]);
}

#[test]
fn bots_are_recorded_from_every_actor_source() {
    let bot = |name: &str| Actor::new(Login::new(name).unwrap(), ActorKind::Bot, String::new());
    let time = Timestamp::new(10);
    let comment = |name: &str| {
        Comment::new(
            CommentId::new(name.into()),
            bot(name),
            time,
            String::new(),
            target(),
        )
    };
    let pr = request_with(reference(1), bot("author"))
        .with_reviews(
            vec![],
            vec![ReviewOpinion::new(
                ReviewId::new("review".into()),
                bot("reviewer"),
                ReviewVerdict::Approved,
                time,
                target(),
            )],
        )
        .with_comments(vec![comment("thread")], vec![comment("top")]);
    let snapshot = Snapshot::new(time, Viewer::new(account()), vec![pr, request(2)]).unwrap();
    let mut settings = Settings::default_for(account());
    assert!(settings.record_bots(&snapshot));
    let mut expected = BTreeMap::from([
        (Login::new("author").unwrap(), false),
        (Login::new("reviewer").unwrap(), false),
        (Login::new("thread").unwrap(), false),
        (Login::new("top").unwrap(), false),
    ]);
    assert_eq!(settings.known_bots().bots(), &expected);

    let reviewer = Login::new("reviewer").unwrap();
    settings.set_bot_treatment(&reviewer, true).unwrap();
    expected.insert(reviewer, true);
    assert!(!settings.record_bots(&snapshot));
    assert_eq!(settings.known_bots().bots(), &expected);
}

#[test]
fn known_bots_decide_who_counts_as_human() {
    let bots = KnownBots::new(vec![
        (Login::new("off").unwrap(), false),
        (Login::new("on").unwrap(), true),
    ])
    .unwrap();
    for (name, kind, expected) in [
        ("human", ActorKind::Human, true),
        ("unknown", ActorKind::Bot, false),
        ("off", ActorKind::Bot, false),
        ("on", ActorKind::Bot, true),
    ] {
        let actor = Actor::new(Login::new(name).unwrap(), kind, String::new());
        assert_eq!(bots.treats_as_human(&actor), expected, "{name}");
    }
}

#[test]
fn unmuted_new_activity_ignores_muted_repositories() {
    let muted = MutedRepositories::new(vec![(host(), repo())]).unwrap();
    let mut tracked = TrackedPullRequests::new(account());
    tracked
        .record_sync(
            snapshot(&[1]),
            BTreeMap::new(),
            BTreeMap::from([(reference(1), Timestamp::new(10))]),
        )
        .unwrap();
    assert!(!tracked.has_unmuted_new_activity(&muted));

    let other = RepositoryName::new("acme".into(), "other".into()).unwrap();
    let reference = PullRequestRef::new(host(), other, 1).unwrap();
    let pr = request_with(
        reference.clone(),
        Actor::new(login(), ActorKind::Human, String::new()),
    );
    let time = Timestamp::new(20);
    let current = Snapshot::new(time, Viewer::new(account()), vec![request(1), pr]).unwrap();
    tracked
        .record_sync(
            current,
            BTreeMap::new(),
            BTreeMap::from([(reference, time)]),
        )
        .unwrap();
    assert!(tracked.has_unmuted_new_activity(&muted));

    tracked.record_panel_closed(time);
    assert!(!tracked.has_unmuted_new_activity(&muted));
}

#[test]
fn restore_rebuilds_settings_from_their_parts() {
    let mut settings = Settings::default_for(account());
    settings.add_pattern(PatternRule::new(
        PatternKind::FillInTemplate,
        "PLA-{id}".into(),
        false,
    ));
    settings.mute(host(), repo());
    let bot = Login::new("helper[bot]").unwrap();
    settings.record_bot(bot.clone());
    settings.set_bot_treatment(&bot, true).unwrap();
    settings.set_collapsed(collapse_key(), true);
    settings.set_view(View::ByRepository);
    settings.set_launch_at_login(false);
    settings.set_shortcut(Shortcut::new(vec![Modifier::Control], "K".into()).unwrap());
    let locale = Locale::new("ja", &shipped_locales(&["en", "ja"])).unwrap();
    settings.set_language(LanguagePreference::Explicit(locale));

    let parts = SettingsParts {
        account: settings.account().clone(),
        patterns: settings.patterns().to_vec(),
        muted_repositories: settings.muted_repositories().clone(),
        known_bots: settings.known_bots().clone(),
        language: settings.language().clone(),
        view: settings.view(),
        collapse_state: settings.collapse_state().clone(),
        launch_at_login: settings.launch_at_login(),
        shortcut: settings.shortcut().cloned(),
    };
    assert_eq!(Settings::restore(parts), settings);
}

#[test]
fn restore_keeps_patterns_as_saved() {
    let patterns = vec![
        PatternRule::new(PatternKind::FillInTemplate, "{id}".into(), true),
        PatternRule::new(PatternKind::FillInTemplate, "PLA-{id}".into(), false),
    ];
    let settings = Settings::restore(SettingsParts {
        account: account(),
        patterns: patterns.clone(),
        muted_repositories: MutedRepositories::default(),
        known_bots: KnownBots::default(),
        language: LanguagePreference::MatchSystem,
        view: View::ForYou,
        collapse_state: CollapseState::default(),
        launch_at_login: true,
        shortcut: None,
    });
    assert_eq!(settings.patterns(), patterns);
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

proptest! {
    #![proptest_config(strategies::config())]

    #[test]
    fn accepted_open_targets_are_stable(
        scheme in select(vec!["https", "http"]),
        user in select(vec!["", "user@"]),
        domain in select(vec!["github.com", "example.org"]),
        port in select(vec!["", ":8443"]),
        path in "/[a-z0-9/]{0,12}",
    ) {
        let url = format!("{scheme}://{user}{domain}{port}{path}");
        let host = host();
        if let Ok(target) = OpenTarget::new(&url, &host) {
            prop_assert!(target.as_str().starts_with("https://github.com/"));
            prop_assert!(user.is_empty());
            prop_assert!(port.is_empty());
            prop_assert_eq!(OpenTarget::new(target.as_str(), &host), Ok(target));
        }
    }

    #[test]
    fn language_resolves_to_a_shipped_locale(
        extra in subsequence(vec!["ja", "fr", "pt-BR"], 0..=3),
        system in vec(select(vec!["ja-JP", "fr", "de", "pt", "EN-us", ""]), 0..=3),
    ) {
        let mut tags = vec!["en"];
        tags.extend(extra);
        let shipped = shipped_locales(&tags);
        let system: Vec<_> = system.into_iter().map(String::from).collect();
        let resolved = LanguagePreference::MatchSystem.resolve(&system, &shipped);
        prop_assert!(tags.contains(&resolved.tag()));

        let primary = |tag: &str| tag.split('-').next().unwrap().to_ascii_lowercase();
        if !system.iter().any(|s| tags.iter().any(|t| primary(s) == primary(t))) {
            prop_assert_eq!(resolved.tag(), "en");
        }
        for tag in tags {
            let locale = Locale::new(tag, &shipped).unwrap();
            let explicit = LanguagePreference::Explicit(locale.clone());
            prop_assert_eq!(explicit.resolve(&system, &shipped), locale);
        }
    }
}

#[derive(Debug)]
struct SyncInput {
    snapshot: Snapshot,
    readiness: BTreeMap<PullRequestRef, MergeReadiness>,
    event_times: BTreeMap<PullRequestRef, Timestamp>,
}

impl SyncInput {
    fn record(self, tracked: &mut TrackedPullRequests) -> Result<(), ValueError> {
        tracked.record_sync(self.snapshot, self.readiness, self.event_times)
    }
}

fn sync_input(snapshot: Snapshot) -> impl Strategy<Value = SyncInput> {
    let size = snapshot.pull_requests().len();
    (
        proptest::collection::btree_map(
            strategies::pull_request_ref(),
            strategies::readiness(),
            0..=4,
        ),
        proptest::collection::btree_map(
            strategies::pull_request_ref(),
            strategies::timestamp(),
            0..=4,
        ),
        vec(proptest::option::of(strategies::readiness()), size),
        vec(proptest::option::of(strategies::timestamp()), size),
    )
        .prop_map(move |(mut readiness, mut event_times, states, times)| {
            let keys = snapshot.pull_requests().keys();
            for (key, state) in keys.clone().zip(states) {
                if let Some(state) = state {
                    readiness.insert(key.clone(), state);
                }
            }
            for (key, time) in keys.zip(times) {
                if let Some(time) = time {
                    event_times.insert(key.clone(), time);
                }
            }
            SyncInput {
                snapshot: snapshot.clone(),
                readiness,
                event_times,
            }
        })
}

fn two_syncs() -> impl Strategy<Value = (SyncInput, SyncInput)> {
    strategies::snapshot().prop_flat_map(|first| {
        // Reuse references often enough to compare independently generated history.
        let second = prop_oneof![Just(first.clone()), strategies::snapshot()];
        (sync_input(first), second.prop_flat_map(sync_input))
    })
}

proptest! {
    #![proptest_config(strategies::config())]

    #[test]
    fn recorded_history_covers_only_current_pull_requests((first, second) in two_syncs()) {
        let mut tracked = TrackedPullRequests::new(strategies::viewer().account().clone());
        for input in [first, second] {
            let snapshot = input.snapshot.clone();
            input.record(&mut tracked).unwrap();
            for key in tracked.readiness().keys().chain(tracked.event_times().keys()) {
                prop_assert!(snapshot.pull_requests().contains_key(key));
            }
        }
    }

    #[test]
    fn event_times_never_go_back((first, second) in two_syncs()) {
        let mut tracked = TrackedPullRequests::new(strategies::viewer().account().clone());
        first.record(&mut tracked).unwrap();
        let before = tracked.event_times().clone();
        second.record(&mut tracked).unwrap();
        for (key, time) in tracked.event_times() {
            if let Some(previous) = before.get(key) {
                prop_assert!(time >= previous);
            }
        }
    }

    #[test]
    fn a_foreign_snapshot_changes_nothing((first, mut second) in two_syncs(), closed in strategies::timestamp()) {
        let mut tracked = TrackedPullRequests::new(strategies::viewer().account().clone());
        first.record(&mut tracked).unwrap();
        tracked.record_panel_closed(closed);
        let before = tracked.clone();
        second.snapshot = Snapshot::new(
            second.snapshot.fetched_at(), Viewer::new(account()),
            second.snapshot.pull_requests().values().cloned().collect(),
        ).unwrap();
        prop_assert_eq!(second.record(&mut tracked), Err(ValueError::ViewerMismatch));
        prop_assert_eq!(tracked, before);
    }
}
