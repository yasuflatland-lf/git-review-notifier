use crate::fixtures::*;
use crate::strategies;
use grn_domain::{
    activity::AbsenceSummary,
    attention::{Attention, AttentionCategory, Counted, Muted, MutedRepositories},
    display::{ActorLine, Collapsed, Group, NewActivity, Row},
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
};
use proptest::{prelude::*, sample::select};

#[test]
fn access_scope_choices_start_with_the_default_and_switch_both_ways() {
    use AccessScope::{PrivateIncluded, PublicOnly};
    assert_eq!(AccessScope::CHOICES, [PrivateIncluded, PublicOnly]);
    for scope in AccessScope::CHOICES {
        assert_ne!(scope.other(), scope);
        assert_eq!(scope.other().other(), scope);
    }
}

#[test]
fn a_long_multibyte_body_is_cut_at_200_characters() {
    assert_eq!(Excerpt::new(&"日".repeat(250)).as_str(), "日".repeat(200));
    let letters = "é".repeat(199);
    assert_eq!(Excerpt::new(&format!("{letters} abc")).as_str(), letters);
}

#[test]
fn an_excerpt_keeps_exactly_200_characters() {
    let text = "a".repeat(200);
    assert_eq!(Excerpt::new(&text).as_str(), text);
}

#[test]
fn a_blank_body_gives_an_empty_excerpt() {
    for text in ["", " \n\t"] {
        assert!(Excerpt::new(text).is_empty());
    }
}

#[test]
fn the_checks_tab_appends_to_the_pull_request_target() {
    let tab = target("web/pull/2").checks_tab().unwrap();
    assert_eq!(tab.as_str(), "https://github.com/acme/web/pull/2/checks");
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
            PullRequestRef::new(host(), repository("platform"), 0).err(),
            ZeroPullRequestNumber,
        ),
        (
            KnownBots::new(vec![
                (login("sora[bot]"), true),
                (login("sora[bot]"), false),
            ])
            .err(),
            DuplicateBot,
        ),
        (
            Attention::new(AttentionCategory::ReviewFollowUp, Counted::Yes, Muted::No).err(),
            CountedReviewFollowUp,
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
            MutedRepositories::new(vec![
                (host(), repository("platform")),
                (host(), repository("platform")),
            ])
            .err(),
            DuplicateRepository,
        ),
        (Blockers::new(vec![]).err(), EmptyBlockers),
        (WaitReasons::new(vec![]).err(), EmptyWaitReasons),
        (FailedChecks::new(vec![]).err(), EmptyFailedChecks),
        (
            FailedCheck::new("".into(), target("platform/pull/1")).err(),
            EmptyCheckName,
        ),
        (GroupKey::new("".into()).err(), EmptyGroupKey),
        (Sequence::new(0, None).err(), ZeroPosition),
        (Sequence::new(5, Some(3)).err(), PositionPastLength),
        (AbsenceSummary::new(0).err(), EmptyAbsenceSummary),
        (
            Snapshot::new(
                Timestamp::new(0),
                viewer("sora"),
                vec![
                    pull_request("platform", 1, "sora", "Title", 1),
                    pull_request("platform", 1, "sora", "Title", 1),
                ],
            )
            .err(),
            DuplicatePullRequest,
        ),
        (ShippedLocales::new(vec![]).err(), EmptyShippedLocales),
        (ShippedLocales::new(vec!["ja".into()]).err(), MissingEnglish),
        (
            ShippedLocales::new(vec!["en".into(), "".into()]).err(),
            EmptyLocaleTag,
        ),
        (
            ShippedLocales::new(vec!["en".into(), "ja".into(), "ja".into()]).err(),
            DuplicateLocaleTag,
        ),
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
        (
            ActorLine::approved(vec![], Timestamp::new(0), target("platform/pull/1")).err(),
            EmptyActorLine,
        ),
        (
            ActorLine::replied(
                actor("sora"),
                0,
                None,
                Timestamp::new(0),
                target("platform/pull/1"),
            )
            .err(),
            NoUnansweredComments,
        ),
    ] {
        assert_eq!(actual.as_ref(), Some(&expected), "{expected:?}");
    }
}

#[test]
fn adding_twice_keeps_one_entry() {
    let muted = MutedRepositories::default()
        .with(host(), repository("platform"))
        .with(host(), repository("platform"));
    let collapsed = CollapseState::default()
        .with(collapse_key())
        .with(collapse_key());

    assert_eq!(
        muted,
        MutedRepositories::new(vec![(host(), repository("platform"))]).unwrap()
    );
    assert_eq!(collapsed, CollapseState::new(vec![collapse_key()]).unwrap());
}

#[test]
fn removing_an_absent_entry_preserves_the_value() {
    let muted = MutedRepositories::default().with(host(), repository("platform"));
    let other = repository("other");
    let collapsed = CollapseState::default().with(collapse_key());
    let other_key = CollapseKey::Section(SectionKey::Repository(other.clone()));

    assert_eq!(muted.clone().without(&host(), &other), muted);
    assert_eq!(collapsed.clone().without(&other_key), collapsed);
}

#[test]
fn with_treatment_returns_none_for_an_unknown_login() {
    assert_eq!(
        KnownBots::default().with_treatment(&login("sora[bot]"), true),
        None
    );
}

fn group_row() -> Row {
    let text = MarkedText::new("Title".into(), vec![]).unwrap();
    Row::new(
        reference("platform", 1),
        text.clone(),
        text,
        NewActivity::No,
        Muted::No,
        target("platform/pull/1"),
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
    assert_eq!(SearchQuery::empty(), SearchQuery::parse(""));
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
fn known_bots_decide_who_counts_as_human() {
    let bots = KnownBots::new(vec![(login("off[bot]"), false), (login("on[bot]"), true)]).unwrap();
    for (name, expected) in [
        ("human", true),
        ("unknown[bot]", false),
        ("off[bot]", false),
        ("on[bot]", true),
    ] {
        let actor = actor(name);
        assert_eq!(bots.treats_as_human(&actor), expected, "{name}");
    }
}

#[test]
fn recording_requires_a_modifier_and_a_non_modifier_key() {
    for code in ["KeyK", "ShiftLeft"] {
        assert_eq!(
            Shortcut::record(vec![], code),
            Err(ValueError::MissingModifier)
        );
    }
    for code in ["", " ", "ShiftLeft", "ControlRight", "Alt", "MetaLeft"] {
        assert_eq!(
            Shortcut::record(vec![Modifier::Control], code),
            Err(ValueError::MissingKey),
            "{code:?}"
        );
    }
}

const KEY_LABELS: &[(&str, &str)] = &[
    ("Backquote", "`"),
    ("Backslash", "\\"),
    ("BracketLeft", "["),
    ("BracketRight", "]"),
    ("Comma", ","),
    ("Equal", "="),
    ("Minus", "-"),
    ("Period", "."),
    ("Quote", "'"),
    ("Semicolon", ";"),
    ("Slash", "/"),
    ("K", "K"),
    ("1", "1"),
    ("Space", "Space"),
    ("F5", "F5"),
];

#[test]
fn shortcut_labels_match_a_us_keyboard() {
    for &(code, label) in KEY_LABELS {
        let shortcut = Shortcut::record(vec![Modifier::Control], code).unwrap();
        assert_eq!(shortcut.key_label(), label, "{code}");
    }
}

fn shortcut_code() -> impl Strategy<Value = String> {
    let punctuation = KEY_LABELS
        .iter()
        .filter_map(|&(code, label)| (code != label).then_some(code));
    let other = punctuation
        .chain(["F1", "Space", "ArrowUp", "Numpad1"])
        .collect::<Vec<_>>();
    prop_oneof![
        "Key[A-Z]",
        "Digit[0-9]",
        select(other).prop_map(String::from)
    ]
}

proptest! {
    #![proptest_config(strategies::config())]

    #[test]
    fn a_recorded_shortcut_keeps_the_key_position_without_the_prefix(
        modifiers in proptest::sample::subsequence(vec![Modifier::Control, Modifier::Alt, Modifier::Shift, Modifier::Meta], 1..=4),
        code in shortcut_code(),
    ) {
        let shortcut = Shortcut::record(modifiers.clone(), &code).unwrap();
        let expected = code.strip_prefix("Key").or_else(|| code.strip_prefix("Digit")).unwrap_or(&code);
        prop_assert_eq!(shortcut.key(), expected);
        prop_assert_eq!(Shortcut::record(modifiers, shortcut.key()).unwrap(), shortcut);
    }

    #[test]
    fn an_excerpt_is_one_line_of_at_most_200_characters(
        text in "(\\PC|[ \\t\\n\\r\\u{3000}]){0,600}",
    ) {
        let excerpt = Excerpt::new(&text);
        let line = excerpt.as_str();
        let joined = text.split_whitespace().collect::<Vec<_>>().join(" ");
        prop_assert!(line.chars().count() <= Excerpt::MAX_CHARS);
        prop_assert_eq!(line, line.split_whitespace().collect::<Vec<_>>().join(" "));
        prop_assert!(joined.starts_with(line));
        if joined.chars().count() <= Excerpt::MAX_CHARS {
            prop_assert_eq!(line, joined);
        }
        prop_assert_eq!(Excerpt::new(line), excerpt);
    }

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
}
