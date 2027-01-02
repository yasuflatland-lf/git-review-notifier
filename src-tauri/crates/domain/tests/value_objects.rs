use crate::fixtures::*;
use crate::strategies;
use pr_nudger_domain::{
    activity::{AbsenceSummary, ActivityError},
    attention::{Attention, AttentionCategory, AttentionError, Counted, Muted, MutedRepositories},
    display::{ActorLine, Collapsed, DisplayError, Group, NewActivity, ReferenceText, Row},
    error::ValueError,
    grouping::*,
    identity::*,
    language::*,
    marked_text::{MarkedText, MarkedTextError},
    merge_readiness::*,
    open_target::{OpenTarget, OpenTargetError},
    pull_request::*,
    search::SearchQuery,
    section::SectionKey,
    settings::*,
    time::Timestamp,
    tracking::TrackingError,
    update::UpdateError,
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
    for (actual, expected) in [
        (
            Host::new("").err().map(ValueError::from),
            ValueError::from(IdentityError::EmptyHost),
        ),
        (
            Host::new("example.org").err().map(ValueError::from),
            ValueError::from(IdentityError::UnsupportedHost),
        ),
        (
            Login::new("").err().map(ValueError::from),
            ValueError::from(IdentityError::EmptyLogin),
        ),
        (
            RepositoryName::new("".into(), "platform".into())
                .err()
                .map(ValueError::from),
            ValueError::from(IdentityError::EmptyOwner),
        ),
        (
            RepositoryName::new("acme".into(), "".into())
                .err()
                .map(ValueError::from),
            ValueError::from(IdentityError::EmptyRepositoryName),
        ),
        (
            PullRequestRef::new(host(), repository("platform"), 0)
                .err()
                .map(ValueError::from),
            ValueError::from(IdentityError::ZeroPullRequestNumber),
        ),
        (
            KnownBots::new(vec![
                (login("sora[bot]"), true),
                (login("sora[bot]"), false),
            ])
            .err()
            .map(ValueError::from),
            ValueError::from(IdentityError::DuplicateBot),
        ),
        (
            Attention::new(AttentionCategory::ReviewFollowUp, Counted::Yes, Muted::No)
                .err()
                .map(ValueError::from),
            ValueError::from(AttentionError::CountedReviewFollowUp),
        ),
        (
            Attention::new(AttentionCategory::TeamRequest, Counted::Yes, Muted::No)
                .err()
                .map(ValueError::from),
            ValueError::from(AttentionError::CountedTeamRequest),
        ),
        (
            Attention::new(AttentionCategory::Review, Counted::Yes, Muted::Yes)
                .err()
                .map(ValueError::from),
            ValueError::from(AttentionError::CountedMutedRepository),
        ),
        (
            MutedRepositories::new(vec![
                (host(), repository("platform")),
                (host(), repository("platform")),
            ])
            .err()
            .map(ValueError::from),
            ValueError::from(AttentionError::DuplicateRepository),
        ),
        (
            Blockers::new(vec![]).err().map(ValueError::from),
            ValueError::from(MergeReadinessError::EmptyBlockers),
        ),
        (
            WaitReasons::new(vec![]).err().map(ValueError::from),
            ValueError::from(MergeReadinessError::EmptyWaitReasons),
        ),
        (
            FailedChecks::new(vec![]).err().map(ValueError::from),
            ValueError::from(PullRequestError::EmptyFailedChecks),
        ),
        (
            FailedCheck::new("".into(), target("platform/pull/1"))
                .err()
                .map(ValueError::from),
            ValueError::from(PullRequestError::EmptyCheckName),
        ),
        (
            GroupKey::new("".into()).err().map(ValueError::from),
            ValueError::from(GroupingError::EmptyGroupKey),
        ),
        (
            Sequence::new(0, None).err().map(ValueError::from),
            ValueError::from(GroupingError::ZeroPosition),
        ),
        (
            Sequence::new(5, Some(3)).err().map(ValueError::from),
            ValueError::from(GroupingError::PositionPastLength),
        ),
        (
            AbsenceSummary::new(0).err().map(ValueError::from),
            ValueError::from(ActivityError::EmptyAbsenceSummary),
        ),
        (
            Snapshot::new(
                Timestamp::new(0),
                viewer("sora"),
                vec![
                    pull_request("platform", 1, "sora", "Title", 1),
                    pull_request("platform", 1, "sora", "Title", 1),
                ],
            )
            .err()
            .map(ValueError::from),
            ValueError::from(PullRequestError::DuplicatePullRequest),
        ),
        (
            ShippedLocales::new(vec![]).err().map(ValueError::from),
            ValueError::from(LanguageError::EmptyShippedLocales),
        ),
        (
            ShippedLocales::new(vec!["ja".into()])
                .err()
                .map(ValueError::from),
            ValueError::from(LanguageError::MissingEnglish),
        ),
        (
            ShippedLocales::new(vec!["en".into(), "".into()])
                .err()
                .map(ValueError::from),
            ValueError::from(LanguageError::EmptyLocaleTag),
        ),
        (
            ShippedLocales::new(vec!["en".into(), "ja".into(), "ja".into()])
                .err()
                .map(ValueError::from),
            ValueError::from(LanguageError::DuplicateLocaleTag),
        ),
        (
            Locale::new("fr", &shipped_locales(&["en"]))
                .err()
                .map(ValueError::from),
            ValueError::from(LanguageError::UnshippedLocale),
        ),
        (
            Shortcut::new(vec![], "K".into())
                .err()
                .map(ValueError::from),
            ValueError::from(SettingsError::MissingModifier),
        ),
        (
            Shortcut::new(vec![Modifier::Control], "".into())
                .err()
                .map(ValueError::from),
            ValueError::from(SettingsError::MissingKey),
        ),
        (
            CollapseState::new(vec![collapse_key(), collapse_key()])
                .err()
                .map(ValueError::from),
            ValueError::from(SettingsError::DuplicateCollapseKey),
        ),
        (
            ActorLine::approved(vec![], Timestamp::new(0), target("platform/pull/1"))
                .err()
                .map(ValueError::from),
            ValueError::from(DisplayError::EmptyActorLine),
        ),
        (
            ActorLine::replied(
                actor("sora"),
                0,
                None,
                Timestamp::new(0),
                target("platform/pull/1"),
            )
            .err()
            .map(ValueError::from),
            ValueError::from(DisplayError::NoUnansweredComments),
        ),
    ] {
        assert_eq!(actual.as_ref(), Some(&expected), "{expected:?}");
    }
}

#[test]
fn value_error_shows_the_text_of_the_error_it_wraps() {
    fn check<E: Clone + std::fmt::Display>(error: E)
    where
        ValueError: From<E>,
    {
        assert_eq!(
            ValueError::from(error.clone()).to_string(),
            error.to_string()
        );
    }

    check(IdentityError::EmptyHost);
    check(AttentionError::CountedReviewFollowUp);
    check(MergeReadinessError::EmptyBlockers);
    check(PullRequestError::EmptyFailedChecks);
    check(GroupingError::EmptyGroupKey);
    check(DisplayError::GroupTooSmall);
    check(OpenTargetError::InvalidUrl);
    check(ActivityError::EmptyAbsenceSummary);
    check(TrackingError::ViewerMismatch);
    check(LanguageError::EmptyShippedLocales);
    check(SettingsError::MissingModifier);
    check(MarkedTextError::InvalidTextRange);
    check(UpdateError::InvalidAppVersion);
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
        ReferenceText::new(None, text),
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
        Group::new(key, None, vec![row.clone(), row], Collapsed::No, None),
        Err(DisplayError::DuplicatePullRequest)
    );
}

#[test]
fn group_requires_two_rows() {
    let key = GroupKey::new("A1".into()).unwrap();
    for rows in [vec![], vec![group_row()]] {
        assert_eq!(
            Group::new(key.clone(), None, rows, Collapsed::No, None),
            Err(DisplayError::GroupTooSmall)
        );
    }
}

#[test]
fn marked_text_splits_marks_at_byte_offsets() {
    let text = MarkedText::new("abécdef".into(), vec![0..1, 2..5, 6..8]).unwrap();
    let (left, right) = text.split_at(4).unwrap();
    assert_eq!(
        left,
        MarkedText::new("abé".into(), vec![0..1, 2..4]).unwrap()
    );
    assert_eq!(
        right,
        MarkedText::new("cdef".into(), vec![0..1, 2..4]).unwrap()
    );
}

#[test]
fn marked_text_rejects_invalid_split_offsets() {
    for at in [1, 3] {
        assert_eq!(
            MarkedText::plain("é".into()).split_at(at),
            Err(MarkedTextError::InvalidTextRange)
        );
    }
}

#[test]
fn marked_text_rejects_bad_ranges() {
    use MarkedTextError::{EmptyTextRange, InvalidTextRange, UnorderedTextRanges};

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
    use OpenTargetError::*;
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

/// Four fixed keys, of which a property takes any subset: the Review and Respond category sections,
/// the repository section for acme/api, and the group "P-1" inside that repository section.
fn collapse_keys() -> Vec<CollapseKey> {
    let repo = SectionKey::Repository(repository("api"));
    vec![
        CollapseKey::Section(SectionKey::Category(AttentionCategory::Review)),
        CollapseKey::Section(SectionKey::Category(AttentionCategory::Respond)),
        CollapseKey::Section(repo.clone()),
        CollapseKey::Group(repo, GroupKey::new("P-1".into()).unwrap()),
    ]
}

/// Up to 10 characters from "ab", space, tab, U+3000, "é", "σ" and "日", with marks on runs of whole characters.
/// Two marks never touch, so `MarkedText::new` accepts the result.
fn marked_text() -> impl Strategy<Value = MarkedText> {
    let character = select(vec!['a', 'b', ' ', '\t', '\u{3000}', 'é', 'σ', '日']);
    prop::collection::vec((character, any::<bool>()), 0..=10).prop_map(|characters| {
        let mut text = String::new();
        let mut ranges = Vec::new();
        let mut start = None;
        for (ch, marked) in characters {
            if marked {
                start.get_or_insert(text.len());
            } else if let Some(from) = start.take() {
                ranges.push(from..text.len());
            }
            text.push(ch);
        }
        if let Some(from) = start {
            ranges.push(from..text.len());
        }
        MarkedText::new(text, ranges).unwrap()
    })
}

/// Favor cuts next to whitespace while keeping every character boundary possible.
fn marked_text_with_pattern() -> impl Strategy<Value = (MarkedText, (usize, usize))> {
    marked_text().prop_flat_map(|value| {
        let text = value.text();
        let mut boundaries: Vec<_> = text.char_indices().map(|(i, _)| i).collect();
        boundaries.push(text.len());
        for (i, ch) in text.char_indices() {
            if ch.is_whitespace() {
                boundaries.push(i);
                boundaries.push(i + ch.len_utf8());
            }
        }
        let boundary = select(boundaries);
        let offset = 0..=text.len() + 3;
        let range = prop_oneof![
            8 => (boundary.clone(), boundary.clone()).prop_map(|(a, b)| (a.min(b), a.max(b))),
            1 => (offset.clone(), offset),
            1 => (boundary, text.len() + 1..=text.len() + 3),
        ];
        (Just(value), range)
    })
}

fn characters(value: &MarkedText) -> Vec<(char, bool)> {
    value
        .text()
        .char_indices()
        .map(|(i, ch)| (ch, value.ranges().iter().any(|range| range.contains(&i))))
        .collect()
}

fn rebuild(value: &MarkedText) -> Result<MarkedText, MarkedTextError> {
    MarkedText::new(value.text().into(), value.ranges().to_vec())
}

#[test]
fn recording_requires_a_modifier_and_a_non_modifier_key() {
    for code in ["KeyK", "ShiftLeft"] {
        assert_eq!(
            Shortcut::record(vec![], code),
            Err(SettingsError::MissingModifier)
        );
    }
    for code in ["", " ", "ShiftLeft", "ControlRight", "Alt", "MetaLeft"] {
        assert_eq!(
            Shortcut::record(vec![Modifier::Control], code),
            Err(SettingsError::MissingKey),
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
    fn muted_repositories_behave_as_a_set(
        muted in strategies::muted(), repo in strategies::repository_name(),
    ) {
        let reference = PullRequestRef::new(host(), repo.clone(), 1).unwrap();
        let added = muted.clone().with(host(), repo.clone());
        let removed = muted.clone().without(&host(), &repo);
        prop_assert!(added.contains(&reference));
        prop_assert_eq!(&added.clone().with(host(), repo.clone()), &added);
        prop_assert!(!removed.contains(&reference));
        prop_assert_eq!(&removed.clone().without(&host(), &repo), &removed);
        if muted.contains(&reference) {
            prop_assert_eq!(added, muted);
        } else {
            prop_assert_eq!(&removed, &muted);
            prop_assert_eq!(added.repositories().len(), muted.repositories().len() + 1);
            prop_assert_eq!(added.without(&host(), &repo), muted);
        }
    }

    #[test]
    fn collapse_state_behaves_as_a_set(
        keys in prop::sample::subsequence(collapse_keys(), 0..=4),
        key in select(collapse_keys()),
    ) {
        let state = CollapseState::new(keys).unwrap();
        let added = state.clone().with(key.clone());
        let removed = state.clone().without(&key);
        prop_assert!(added.keys().contains(&key));
        prop_assert_eq!(&added.clone().with(key.clone()), &added);
        prop_assert!(!removed.keys().contains(&key));
        prop_assert_eq!(&removed.clone().without(&key), &removed);
        if state.keys().contains(&key) {
            prop_assert_eq!(added, state);
        } else {
            prop_assert_eq!(&removed, &state);
            prop_assert_eq!(added.keys().len(), state.keys().len() + 1);
            prop_assert_eq!(added.without(&key), state);
        }
    }

    #[test]
    fn joined_text_keeps_every_character_and_its_mark(
        left in marked_text(), right in marked_text(), separator in "[ /]{0,2}",
    ) {
        let mut expected = characters(&left);
        expected.extend(separator.chars().map(|ch| (ch, false)));
        expected.extend(characters(&right));
        let joined = left.joined(&separator, right);
        prop_assert_eq!(rebuild(&joined), Ok(joined.clone()));
        prop_assert_eq!(characters(&joined), expected);
    }

    #[test]
    fn removing_a_pattern_matches_a_character_model(
        (value, (start, end)) in marked_text_with_pattern(),
    ) {
        let result = value.clone().without_pattern(start..end);
        let text = value.text();
        if text.get(start..end).is_none() {
            prop_assert_eq!(result, value);
            return Ok(());
        }
        prop_assert_eq!(rebuild(&result), Ok(result.clone()));
        let original = characters(&value);
        let mut expected = original[..text[..start].chars().count()].to_vec();
        let suffix = &original[text[..end].chars().count()..];
        let trim_join = expected.last().is_none_or(|(ch, _)| ch.is_whitespace());
        expected.extend(suffix.iter().skip_while(|(ch, _)| trim_join && ch.is_whitespace()));
        let visible = |(ch, _): &(char, bool)| !ch.is_whitespace();
        if let Some(first) = expected.iter().position(visible) {
            let last = expected.iter().rposition(visible).unwrap();
            prop_assert_eq!(characters(&result), &expected[first..=last]);
        } else {
            prop_assert_eq!(result, value);
        }
    }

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
