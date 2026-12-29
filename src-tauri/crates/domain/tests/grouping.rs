use grn_domain::{
    grouping::*,
    identity::{Host, PullRequestRef, RepositoryName},
};

fn key(name: &str) -> GroupKey {
    GroupKey::new(name.into()).unwrap()
}

fn sequence(position: u32, length: Option<u32>) -> Option<Sequence> {
    Some(Sequence::new(position, length).unwrap())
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
        assert_eq!(
            PatternTemplate::parse(source),
            Err(error.clone()),
            "{source}"
        );
        assert_eq!(
            preview(source, &[]),
            PatternPreview::Rejected(error),
            "{source}"
        );
    }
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
        assert_eq!(group.name(), raw);
    }
}

fn reference(number: u32) -> PullRequestRef {
    PullRequestRef::new(
        Host::new("github.com").unwrap(),
        RepositoryName::new("acme".into(), "app".into()).unwrap(),
        number,
    )
    .unwrap()
}

#[test]
fn preview_preserves_key_order_and_sorts_members_by_sequence() {
    let titles = [
        (reference(1), "A9 1".into()),
        (reference(2), "unrelated".into()),
        (reference(3), "é A2 0".into()),
        (reference(4), "A9 3".into()),
        (reference(5), "A1".into()),
    ];
    let member = |number, sequence, matched| PreviewMember {
        pull_request: reference(number),
        sequence,
        matched,
    };
    assert_eq!(
        preview("A{id} {n}", &titles),
        PatternPreview::Result {
            groups: vec![
                PreviewGroup {
                    key: key("A9"),
                    members: vec![
                        member(4, sequence(3, None), 0..4),
                        member(1, sequence(1, None), 0..4)
                    ]
                },
                PreviewGroup {
                    key: key("A2"),
                    members: vec![member(3, None, 3..7)]
                },
            ],
            unmatched: 2,
        }
    );
}

#[test]
fn preview_keeps_input_order_for_equal_positions_and_missing_sequences() {
    let titles = [
        (reference(6), "A1 0/3".into()),
        (reference(5), "A1 2/3".into()),
        (reference(4), "A1 1/3".into()),
        (reference(3), "A1 4/3".into()),
        (reference(2), "A1 3/3".into()),
        (reference(1), "A1 2/5".into()),
    ];
    let PatternPreview::Result { groups, .. } = preview("A{id} {n}/{total}", &titles) else {
        panic!("expected a valid template");
    };
    let numbers: Vec<_> = groups[0]
        .members
        .iter()
        .map(|member| member.pull_request.number())
        .collect();
    assert_eq!(numbers, [2, 5, 1, 4, 6, 3]);
}
