use std::ops::Range;

use grn_domain::identity::RepositoryName;
use grn_domain::search::{
    FieldMatches, SearchQuery, SearchableFields, match_fields, match_repository,
};

fn one(range: Range<usize>) -> Vec<Range<usize>> {
    vec![range]
}

fn check_slices(text: &str, ranges: &[Range<usize>]) {
    for range in ranges {
        assert!(!text[range.clone()].is_empty());
    }
}

#[test]
fn words_can_match_different_fields_and_multiple_actors() {
    let fields = SearchableFields {
        title: "Fix API",
        repository: "acme/api",
        number: "#1412",
        actor_names: &["Mika", "Ken", "api-bot"],
    };
    let empty = FieldMatches {
        title: vec![],
        repository: vec![],
        number: vec![],
        actor_names: vec![vec![], vec![], vec![]],
    };
    let cases = [
        ("", Some(empty.clone())),
        ("  \t ", Some(empty.clone())),
        ("fix missing", None),
        ("ap ia", None),
        (
            "aPi",
            Some(FieldMatches {
                title: one(4..7),
                repository: one(5..8),
                actor_names: vec![vec![], vec![], one(0..3)],
                ..empty
            }),
        ),
        (
            "KEN #14 acme fix mi",
            Some(FieldMatches {
                title: one(0..3),
                repository: one(0..4),
                number: one(0..3),
                actor_names: vec![one(0..2), one(0..3), vec![]],
            }),
        ),
    ];

    for (query, expected) in cases {
        let actual = match_fields(&fields, &SearchQuery::parse(query));
        assert_eq!(actual, expected, "{query:?}");
        if let Some(matches) = actual {
            check_slices(fields.title, &matches.title);
            check_slices(fields.repository, &matches.repository);
            check_slices(fields.number, &matches.number);
            for (name, ranges) in fields.actor_names.iter().zip(&matches.actor_names) {
                check_slices(name, ranges);
            }
        }
    }
}

#[test]
fn highlights_use_original_byte_offsets_and_join_connected_matches() {
    for (title, query, expected) in [
        ("Fix fix FIX", "fix", vec![0..3, 4..7, 8..11]),
        ("aaa", "aa", one(0..3)),
        ("abcde", "cde abc", one(0..5)),
        ("abcd", "abcd b", one(0..4)),
        ("fix", "fix fi", one(0..3)),
        ("abcdef", "def abc", one(0..6)),
        ("🦀Été", "ÉTÉ", one(4..9)),
        ("İxİ", "i", vec![0..2, 3..5]),
        ("İxİ", "\u{307}", vec![0..2, 3..5]),
        ("İxİ", "x", one(2..3)),
        ("i\u{307}", "İ", one(0..3)),
        ("ΟΔΟΣ", "ΟΔΟΣ", one(0..8)),
        ("οδος", "ΟΔΟΣ", one(0..8)),
        ("ΟΔΟΣ", "οδος", one(0..8)),
        ("οδος", "οδοσ", one(0..8)),
    ] {
        let fields = SearchableFields {
            title,
            repository: "acme/api",
            number: "#1",
            actor_names: &[],
        };
        let matches = match_fields(&fields, &SearchQuery::parse(query)).unwrap();
        assert_eq!(matches.title, expected, "{title:?}, {query:?}");
        check_slices(title, &matches.title);
        assert!(matches.actor_names.is_empty());
    }
}

#[test]
fn repository_ranges_include_the_owner_and_slash() {
    let name = RepositoryName::new("İce".into(), "ice-api".into()).unwrap();
    for (query, expected) in [
        ("", Some(vec![])),
        ("api missing", None),
        ("API ce", Some(vec![2..4, 6..8, 9..12])),
        ("ce/ /ic ice", Some(one(2..8))),
        ("i", Some(vec![0..2, 5..6, 11..12])),
    ] {
        let actual = match_repository(&name, &SearchQuery::parse(query));
        assert_eq!(actual, expected, "{query:?}");
        if let Some(ranges) = actual {
            check_slices("İce/ice-api", &ranges);
        }
    }
}
