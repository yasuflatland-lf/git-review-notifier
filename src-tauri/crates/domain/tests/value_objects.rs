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

fn characters(value: &MarkedText) -> Vec<(char, bool)> {
    value
        .text()
        .char_indices()
        .map(|(i, ch)| (ch, value.ranges().iter().any(|range| range.contains(&i))))
        .collect()
}

fn rebuild(value: &MarkedText) -> Result<MarkedText, ValueError> {
    MarkedText::new(value.text().into(), value.ranges().to_vec())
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
        prop_assert_eq!(removed.clone().without(&host(), &repo), removed);
        if muted.contains(&reference) {
            prop_assert_eq!(added, muted);
        } else {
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
        prop_assert_eq!(removed.clone().without(&key), removed);
        if state.keys().contains(&key) {
            prop_assert_eq!(added, state);
        } else {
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
        value in marked_text(), start in 0usize..=34, end in 0usize..=34,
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
