use crate::fixtures::*;
use crate::strategies;

use pr_nudger_domain::{
    grouping::*,
    pull_request::{PullRequestSnapshot, ReviewRequestTarget, Snapshot},
    time::Timestamp,
};
use proptest::prelude::*;
use std::collections::BTreeMap;
use std::ops::Range;

fn key(name: &str) -> GroupKey {
    GroupKey::new(name.into()).unwrap()
}

fn sequence(position: u32, length: Option<u32>) -> Option<Sequence> {
    Some(Sequence::new(position, length).unwrap())
}

#[test]
fn group_keys_hold_only_matching_titles() {
    let rules = [
        PatternRule::new(PatternKind::FillInTemplate, "OPS-{id}".into(), false),
        PatternRule::new(PatternKind::FillInTemplate, "PLA-{id}".into(), true),
    ];
    let snapshot = Snapshot::new(
        Timestamp::new(10),
        viewer("sora"),
        vec![
            pull_request("platform", 1, "kai", "PLA-482 Fix typo", 1),
            pull_request("platform", 2, "kai", "OPS-17 Rotate keys", 1),
        ],
    )
    .unwrap();
    assert_eq!(
        group_keys(&rules, &snapshot),
        BTreeMap::from([(reference("platform", 1), key("PLA-482"))])
    );
}

fn progress(requests: Vec<PullRequestSnapshot>) -> SeriesProgressIndex {
    let rules = ["PLA-{id} {n}/{total}", "PLA-{id} {n}", "PLA-{id}"]
        .map(|text| PatternRule::new(PatternKind::FillInTemplate, text.into(), true));
    let snapshot = Snapshot::new(Timestamp::new(10), viewer("sora"), requests).unwrap();
    series_progress(&rules, &snapshot)
}

#[test]
fn authored_progress_counts_positions_no_longer_open() {
    for (first, done) in [(3, 2), (1, 0)] {
        let requests = (first..=5)
            .map(|n| pull_request("api", n, "sora", &format!("PLA-1 {n}/5"), 1))
            .collect();
        let result = progress(requests).authored(&key("PLA-1")).unwrap();
        assert_eq!(result.kind(), ProgressKind::Merged);
        assert_eq!(result.done(), done);
        assert_eq!(result.total(), 5);
    }
}

#[test]
fn authored_progress_requires_distinct_positions_and_a_common_length() {
    for (first, second, repo) in [
        ("PLA-1 3/5", "PLA-1 4", "api"),
        ("PLA-1 3/5", "PLA-1", "api"),
        ("PLA-1 3/5", "PLA-1 6/5", "api"),
        ("PLA-1 3/5", "PLA-1 4/6", "api"),
        ("PLA-1 2/3", "PLA-1 2/3", "api"),
        ("PLA-1 2/3", "PLA-1 2/3", "web"),
    ] {
        let index = progress(vec![
            pull_request("api", 1, "sora", first, 1),
            pull_request(repo, 2, "sora", second, 1),
        ]);
        assert_eq!(
            index.authored(&key("PLA-1")),
            None,
            "{first}, {second} in {repo}"
        );
    }
}

#[test]
fn mixed_authors_leave_only_reviewing_progress() {
    let index = progress(vec![
        pull_request("api", 1, "sora", "PLA-1 1/5", 1),
        pull_request("api", 2, "sora", "PLA-1 2/5", 1),
        pull_request("web", 1, "kai", "PLA-1 3/5", 1)
            .with_reviews(vec![ReviewRequestTarget::Me], vec![]),
    ]);
    assert_eq!(index.authored(&key("PLA-1")), None);
    assert_eq!(
        index.reviewing(&key("PLA-1")),
        Some(SeriesProgress::new(ProgressKind::Reviewed, 0, 1).unwrap())
    );
}

#[test]
fn reviewing_progress_counts_personal_requests_and_reviews_across_repositories() {
    use ReviewRequestTarget::{Me, Team};
    let index = progress(vec![
        pull_request("api", 1, "kai", "PLA-1", 1).with_reviews(vec![Me], vec![]),
        pull_request("api", 2, "ci[bot]", "PLA-1", 1).with_reviews(vec![Team, Me], vec![]),
        pull_request("web", 1, "kai", "PLA-1", 1)
            .with_viewer_latest_review(Some(Timestamp::new(1))),
        pull_request("web", 2, "kai", "PLA-1", 1).with_reviews(vec![Team], vec![]),
        pull_request("web", 3, "kai", "PLA-2", 1).with_reviews(vec![Team], vec![]),
    ]);
    assert_eq!(
        index.reviewing(&key("PLA-1")),
        Some(SeriesProgress::new(ProgressKind::Reviewed, 1, 3).unwrap())
    );
    assert_eq!(index.reviewing(&key("PLA-2")), None);
}

#[test]
fn a_new_personal_request_takes_precedence_over_an_earlier_review() {
    let index = progress(vec![
        pull_request("api", 1, "kai", "PLA-1", 2)
            .with_viewer_latest_review(Some(Timestamp::new(1)))
            .with_reviews(vec![ReviewRequestTarget::Me], vec![]),
    ]);
    assert_eq!(
        index.reviewing(&key("PLA-1")),
        Some(SeriesProgress::new(ProgressKind::Reviewed, 0, 1).unwrap())
    );
}

#[test]
fn a_disabled_pattern_gives_no_progress() {
    let rules = [PatternRule::new(
        PatternKind::FillInTemplate,
        "PLA-{id} {n}/{total}".into(),
        false,
    )];
    let snapshot = Snapshot::new(
        Timestamp::new(10),
        viewer("sora"),
        vec![
            pull_request("api", 1, "sora", "PLA-1 1/2", 1),
            pull_request("api", 2, "kai", "PLA-2 1/2", 1)
                .with_reviews(vec![ReviewRequestTarget::Me], vec![]),
        ],
    )
    .unwrap();
    assert_eq!(
        series_progress(&rules, &snapshot),
        SeriesProgressIndex::default()
    );
}

#[test]
fn series_progress_rejects_invalid_counts() {
    assert_eq!(
        SeriesProgress::new(ProgressKind::Merged, 0, 0),
        Err(GroupingError::EmptySeries)
    );
    assert_eq!(
        SeriesProgress::new(ProgressKind::Reviewed, 2, 1),
        Err(GroupingError::DonePastTotal)
    );
}

#[test]
fn examples() {
    for (source, title, name, order, matched) in [
        (
            "PLA-{id} {n}/{total}",
            "PLA-482 2/3 Add retry policy type",
            "PLA-482",
            sequence(2, Some(3)),
            "PLA-482 2/3",
        ),
        (
            "[PLA-{id}] ({n} of {total})",
            "[PLA-482] (1 of 3) Extract helper",
            "[PLA-482",
            sequence(1, Some(3)),
            "[PLA-482] (1 of 3)",
        ),
        (
            "OPS-{id} part {n}",
            "OPS-17 part 4 Rotate keys",
            "OPS-17",
            sequence(4, None),
            "OPS-17 part 4",
        ),
        (
            "A{id} {n}/{total}",
            "A4294967296 1/3",
            "A4294967296",
            sequence(1, Some(3)),
            "A4294967296 1/3",
        ),
        ("PLA-{id}", "PLA-482 Fix typo", "PLA-482", None, "PLA-482"),
    ] {
        assert_eq!(
            PatternTemplate::parse(source).unwrap().match_title(title),
            Some(TitleMatch {
                key: key(name),
                sequence: order,
                matched: 0..matched.len()
            }),
            "{source}"
        );
    }
}

#[test]
fn rejected_templates_and_error_priority() {
    use TemplateError::*;
    for (source, error) in [
        ("A{n}", MissingId),
        ("A{id}{id}", DuplicateSlot(Slot::Id)),
        ("A{id}/{total}", TotalWithoutN),
        ("{id}", NothingBeforeId),
        ("A{id}{other}", UnknownSlot("other".into())),
        ("", MissingId),
        ("{}", UnknownSlot(String::new())),
        ("{n}{id}", NothingBeforeId),
        ("{total}", MissingId),
        ("{id}{total}", TotalWithoutN),
        ("{n}{n}{bad}", DuplicateSlot(Slot::N)),
        ("{bad}{total}{total}", UnknownSlot("bad".into())),
        ("{total}{total}", DuplicateSlot(Slot::Total)),
    ] {
        assert_eq!(PatternTemplate::parse(source), Err(error), "{source}");
    }
    assert_eq!(
        preview("A{n}", &[]),
        PatternPreview::Rejected(TemplateError::MissingId)
    );
}

#[test]
fn slots_include_braces_and_duplicates_even_on_invalid_input() {
    assert_eq!(
        PatternTemplate::slots("é{{id}}{}{n}{bad}{n}{total}{"),
        vec![
            (Slot::Id, 3..7),
            (Slot::N, 10..13),
            (Slot::N, 18..21),
            (Slot::Total, 21..28)
        ]
    );
}

#[test]
fn literals_whitespace_and_leftmost_byte_ranges() {
    for (source, title, expected) in [
        (
            "X {id}",
            "🚀 X\t\u{2003}7 more X 88",
            Some((5..11, "X\t\u{2003}7")),
        ),
        (" {id}", " 12", Some((0..3, " 12"))),
        ("X  {id}", "X 1", None),
        ("X  {id}", "X \t1", Some((0..4, "X \t1"))),
        ("X\t{id}", "X 1", None),
        ("X{id}", "x1", None),
        ("X{id}", "X１", None),
        ("{{id}}", "{42}", Some((0..4, "{42"))),
        ("X{id}!", "X1? X22!", Some((4..8, "X22"))),
    ] {
        let found = PatternTemplate::parse(source).unwrap().match_title(title);
        assert_eq!(
            found.as_ref().map(|m| (m.matched.clone(), m.key.name())),
            expected,
            "{source:?} {title:?}"
        );
    }
}

#[test]
fn greedy_slots_and_spaces_leave_room_for_the_suffix() {
    for (source, title, name, order) in [
        ("A{id}{n}", "A1234", "A123", sequence(4, None)),
        ("X{n}{id}", "X123", "X123", sequence(12, None)),
        ("A{id}{n}{total}", "A1234", "A12", sequence(3, Some(4))),
        ("A{id}23", "A12323", "A123", None),
        ("A{id} \t{n}", "A1 \t\t2", "A1", sequence(2, None)),
        (
            "{total}/{n} X{id}",
            "3/2 X4",
            "3/2 X4",
            sequence(2, Some(3)),
        ),
    ] {
        assert_eq!(
            PatternTemplate::parse(source).unwrap().match_title(title),
            Some(TitleMatch {
                key: key(name),
                sequence: order,
                matched: 0..title.len()
            }),
            "{source}"
        );
    }
    let template = PatternTemplate::parse(&format!("A{}{{id}}!", " ".repeat(64))).unwrap();
    assert_eq!(
        template.match_title(&format!("A{}1?", " ".repeat(256))),
        None
    );
}

#[test]
fn position_can_equal_length_up_to_u32_max() {
    let template = PatternTemplate::parse("A{id} {n}/{total}").unwrap();
    for (title, value) in [("A1 3/3", 3), ("A1 4294967295/4294967295", u32::MAX)] {
        assert_eq!(
            template.match_title(title).unwrap().sequence,
            sequence(value, Some(value)),
            "{title}"
        );
    }
}

#[test]
fn invalid_numbers_keep_the_match() {
    let template = PatternTemplate::parse("A{id} {n}/{total}").unwrap();
    for title in ["A1 0/3", "A1 5/3", "A1 4294967296/3", "A1 1/4294967296"] {
        let found = template.match_title(title).unwrap();
        assert_eq!(found.sequence, None, "{title}");
        assert_eq!(found.matched, 0..title.len());
    }
}

#[test]
fn pattern_lists_reject_the_first_enabled_rejected_template() {
    let rule = |source: &str, enabled| {
        PatternRule::new(PatternKind::FillInTemplate, source.into(), enabled)
    };
    assert_eq!(
        PatternList::new(vec![
            rule("", false),
            rule("Fix-{id}", true),
            rule("{id}", true)
        ]),
        Err(PatternError {
            index: 2,
            error: TemplateError::NothingBeforeId,
        })
    );

    let rules = vec![rule("{bad}", false), rule("Fix-{id}", true)];
    let list = PatternList::new(rules.clone()).unwrap();
    assert_eq!(list.into_rules(), rules);
}

#[test]
fn first_enabled_valid_match_wins() {
    let rule = |source: &str, enabled| {
        PatternRule::new(PatternKind::FillInTemplate, source.into(), enabled)
    };
    let first = rule("B{id}", true);
    let second = rule("A{id}", true);
    for (rules, expected) in [
        (vec![first.clone(), second.clone()], Some("B2")),
        (vec![second.clone(), first], Some("A1")),
        (vec![rule("B{id}", false), second.clone()], Some("A1")),
        (
            vec![rule("{id}", true), rule("C{id}", true), second],
            Some("A1"),
        ),
        (vec![], None),
    ] {
        assert_eq!(
            apply_patterns(&rules, "A1 B2").map(|m| m.key),
            expected.map(key)
        );
    }
}

#[test]
fn display_strips_only_unpaired_edge_brackets() {
    for (raw, display) in [
        ("[<-] PLA-1", "[<-] PLA-1"),
        ("(a<b) PLA-2", "(a<b) PLA-2"),
        ("[PLA-482", "PLA-482"),
        ("[[OPS] A1", "[OPS] A1"),
        ("ABC]}>", "ABC"),
        ("{[<X>]", "[<X>]"),
        ("([{}])", "([{}])"),
        ("<X(Y)>]", "<X(Y)>"),
        ("X[Y", "X[Y"),
        ("]é(", "é"),
        ("[)", ""),
        ("(X]", "X"),
        ("[X)", "X"),
    ] {
        let group = key(raw);
        assert_eq!(group.display(), display, "{raw}");
    }
}

#[derive(Clone, Debug)]
enum Piece {
    Literal(char),
    Id,
    N,
    Total,
}

fn template() -> impl Strategy<Value = Vec<Piece>> {
    let piece = prop_oneof![
        5 => prop::sample::select(vec!['A', 'b', '-', '/', ' ', 'é']).prop_map(Piece::Literal),
        2 => Just(Piece::Id),
        1 => Just(Piece::N),
        1 => Just(Piece::Total),
    ];
    prop::collection::vec(piece, 1..=6)
}

fn title() -> impl Strategy<Value = String> {
    r"[Ab/ \té0129-]{0,14}"
}

fn render(pieces: &[Piece]) -> String {
    let mut source = String::new();
    for piece in pieces {
        match piece {
            Piece::Literal(c) => source.push(*c),
            Piece::Id => source.push_str("{id}"),
            Piece::N => source.push_str("{n}"),
            Piece::Total => source.push_str("{total}"),
        }
    }
    source
}

fn parsed_template() -> impl Strategy<Value = (Vec<Piece>, PatternTemplate)> {
    template().prop_filter_map("parsable template", |pieces| {
        let parsed = PatternTemplate::parse(&render(&pieces)).ok()?;
        Some((pieces, parsed))
    })
}

// Random titles rarely match longer templates, so we shape half the titles
// after the template. All titles use the alphabet and 14-character limit of title().
fn comparison_title(pieces: &[Piece]) -> impl Strategy<Value = String> + use<> {
    let mut pattern = String::from(r"[Ab/ \té0129-]?");
    for piece in pieces {
        match piece {
            Piece::Literal(' ') => pattern.push_str(r"[ \t]{1,2}"),
            Piece::Literal(c) => pattern.push(*c),
            _ => pattern.push_str("[0129]{1,2}"),
        }
    }
    pattern.push_str(r"[Ab/ \té0129-]?");
    prop_oneof![title(), prop::string::string_regex(&pattern).unwrap()]
}

type ReferenceMatch = (Range<usize>, String, Option<(u32, Option<u32>)>);

fn reference_match(pieces: &[Piece], title: &str) -> Option<ReferenceMatch> {
    #[derive(Clone, Copy, Default)]
    struct Captures<'a> {
        id_end: usize,
        n: Option<&'a str>,
        total: Option<&'a str>,
    }

    fn search<'a>(
        pieces: &[Piece],
        title: &'a str,
        at: usize,
        captures: Captures<'a>,
    ) -> Option<(usize, Captures<'a>)> {
        let Some((piece, rest)) = pieces.split_first() else {
            return Some((at, captures));
        };
        let accepts: fn(char) -> bool = match piece {
            Piece::Literal(' ') => char::is_whitespace,
            Piece::Literal(c) => {
                title[at..].strip_prefix(*c)?;
                return search(rest, title, at + c.len_utf8(), captures);
            }
            _ => |c| c.is_ascii_digit(),
        };
        let run = title[at..].split(|c| !accepts(c)).next().unwrap();
        run.char_indices().rev().find_map(|(offset, c)| {
            let end = at + offset + c.len_utf8();
            let mut next = captures;
            match piece {
                Piece::Id => next.id_end = end,
                Piece::N => next.n = Some(&title[at..end]),
                Piece::Total => next.total = Some(&title[at..end]),
                Piece::Literal(_) => {}
            }
            search(rest, title, end, next)
        })
    }

    title.char_indices().find_map(|(start, _)| {
        let (end, captures) = search(pieces, title, start, Captures::default())?;
        let name = title[start..captures.id_end].to_owned();
        let order = captures.n.and_then(|digits| {
            let position = digits.parse::<u32>().ok()?;
            let length = captures.total.map(str::parse::<u32>).transpose().ok()?;
            (position >= 1 && length.is_none_or(|limit| position <= limit))
                .then_some((position, length))
        });
        Some((start..end, name, order))
    })
}

proptest! {
    #![proptest_config(strategies::config())]

    #[test]
    fn a_preview_lists_what_grouping_finds_in_first_seen_order(
        source in prop::sample::select(vec![
            "P-{id} {n}/{total}", "P-{id}", "P-{id} {n}", " {id}",
            "[P-{id}] ({n} of {total})", "{id}", "P-{x}",
        ]),
        titles in prop::collection::vec(
            r"(\[?P-[0-9]{1,2}\]?( \(?[0-9]{1,2}(/| of )[0-9]{1,2}\)?)?)? ?[ab é]{0,4}",
            0..=6,
        ),
    ) {
        let titles: Vec<_> = titles.into_iter().enumerate()
            .map(|(i, title)| (reference("api", i as u32 + 1), title)).collect();
        let actual = preview(source, &titles);
        if let Err(error) = PatternTemplate::parse(source) {
            prop_assert_eq!(actual, PatternPreview::Rejected(error));
            return Ok(());
        }
        let rules = [PatternRule::new(PatternKind::FillInTemplate, source.into(), true)];
        let found: Vec<_> = titles.iter().filter_map(|(pr, title)| {
            apply_patterns(&rules, title).map(|matched| (pr, matched))
        }).collect();
        let mut keys = Vec::new();
        for (_, matched) in &found {
            if !keys.contains(&matched.key) {
                keys.push(matched.key.clone());
            }
        }
        let groups = keys.into_iter().map(|key| {
            let mut members: Vec<_> = found.iter()
                .filter(|(_, matched)| matched.key == key)
                .map(|(pr, matched)| PreviewMember {
                    pull_request: (*pr).clone(),
                    sequence: matched.sequence,
                    matched: matched.matched.clone(),
                }).collect();
            members.sort_by_key(|member| std::cmp::Reverse(member.sequence.map(|s| s.position())));
            PreviewGroup { key, members }
        }).collect();
        let unmatched = (titles.len() - found.len()) as u32;
        prop_assert_eq!(actual, PatternPreview::Result { groups, unmatched });
    }

    #[test]
    fn matching_agrees_with_the_reference(
        (pieces, parsed, input) in parsed_template().prop_flat_map(|(pieces, parsed)| {
            let inputs = comparison_title(&pieces);
            (Just(pieces), Just(parsed), inputs)
        }),
    ) {
        let expected = reference_match(&pieces, &input);
        let actual = parsed.match_title(&input).map(|found| {
            let order = found.sequence.map(|s| (s.position(), s.length()));
            (found.matched, found.key.name().to_owned(), order)
        });
        prop_assert_eq!(actual, expected);
    }

    #[test]
    fn a_filled_template_matches(
        (pieces, parsed) in parsed_template().prop_filter("no adjacent slots", |(pieces, _)| {
            pieces.windows(2).all(|pair| pair.iter().any(|p| matches!(p, Piece::Literal(_))))
        }),
        id in "[0-9]{1,3}",
        n in "[0-9]{1,3}",
        total in "[0-9]{1,3}",
    ) {
        let mut input = String::new();
        let mut id_end = 0;
        let mut position = None;
        let mut length = None;
        for piece in pieces {
            match piece {
                Piece::Literal(c) => input.push(c),
                Piece::Id => {
                    input.push_str(&id);
                    id_end = input.len();
                }
                Piece::N => {
                    input.push_str(&n);
                    position = Some(n.parse().unwrap());
                }
                Piece::Total => {
                    input.push_str(&total);
                    length = Some(total.parse().unwrap());
                }
            }
        }
        let expected = position.and_then(|p| Sequence::new(p, length).ok());
        let found = parsed.match_title(&input).unwrap();
        prop_assert_eq!(found.matched, 0..input.len());
        prop_assert_eq!(found.key.name(), &input[..id_end]);
        prop_assert_eq!(found.sequence, expected);
    }

    #[test]
    fn parsing_and_slots_never_panic(
        source in prop_oneof![
            "[A {}idné]{0,12}",
            r"[A é]{1,3}\{id\}[A {}idné]{0,2}(\{n\})?",
        ],
        input in title(),
    ) {
        for (slot, range) in PatternTemplate::slots(&source) {
            let expected = match slot {
                Slot::Id => "{id}",
                Slot::N => "{n}",
                Slot::Total => "{total}",
            };
            prop_assert_eq!(&source[range], expected);
        }
        if let Ok(parsed) = PatternTemplate::parse(&source) {
            let _ = parsed.match_title(&input);
        }
    }

    #[test]
    fn sequence_accepts_exactly_valid_positions(
        position in 0u32..=5,
        length in prop::option::of(0u32..=5),
    ) {
        let valid = position >= 1 && length.is_none_or(|limit| position <= limit);
        prop_assert_eq!(Sequence::new(position, length).is_ok(), valid);
    }
}

#[test]
fn a_rule_keeps_the_result_of_parsing_its_template() {
    for text in ["PLA-{id}", "{id}"] {
        let expected = PatternTemplate::parse(text);
        for enabled in [true, false] {
            let rule = PatternRule::new(PatternKind::FillInTemplate, text.into(), enabled);
            assert_eq!(rule.template(), expected.as_ref());
        }
    }
}
