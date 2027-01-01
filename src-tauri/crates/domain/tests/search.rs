use crate::strategies;

use std::ops::Range;

use pr_nudger_domain::search::{
    FieldMatches, SearchQuery, SearchableFields, match_fields, match_text,
};
use proptest::{collection::vec, prelude::*};

fn one(range: Range<usize>) -> Vec<Range<usize>> {
    vec![range]
}

#[test]
fn words_can_match_different_fields_and_multiple_actors() {
    let fields = SearchableFields {
        title: "Fix API",
        repository: "acme/api",
        number: "#1412",
        actor_names: &["Mika", "Ken", "api-bot"],
    };
    // Title, repository, number, then one entry per actor.
    let empty = vec![vec![]; 6];
    let cases = [
        ("", Some(empty.clone())),
        ("  \t ", Some(empty)),
        ("fix missing", None),
        ("ap ia", None),
        (
            "aPi",
            Some(vec![
                one(4..7),
                one(5..8),
                vec![],
                vec![],
                vec![],
                one(0..3),
            ]),
        ),
        (
            "KEN #14 acme fix mi",
            Some(vec![
                one(0..3),
                one(0..4),
                one(0..3),
                one(0..2),
                one(0..3),
                vec![],
            ]),
        ),
    ];

    for (query, expected) in cases {
        let actual = match_fields(&fields, &SearchQuery::parse(query)).map(|matches| {
            ranges(&matches)
                .map(|marks| marks.to_vec())
                .collect::<Vec<_>>()
        });
        assert_eq!(actual, expected, "{query:?}");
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
        assert_eq!(matches.title.ranges(), expected, "{title:?}, {query:?}");
    }
}

#[test]
fn text_ranges_cover_every_match() {
    for (query, expected) in [
        ("", Some(vec![])),
        ("api missing", None),
        ("API ce", Some(vec![2..4, 6..8, 9..12])),
        ("ce/ /ic ice", Some(one(2..8))),
        ("i", Some(vec![0..2, 5..6, 11..12])),
    ] {
        let actual = match_text("İce/ice-api", &SearchQuery::parse(query))
            .map(|marked| marked.ranges().to_vec());
        assert_eq!(actual, expected, "{query:?}");
    }
}

#[derive(Debug)]
struct SearchCase {
    title: String,
    repository: String,
    number: String,
    actors: Vec<String>,
    words: Vec<String>,
}

fn search_case() -> impl Strategy<Value = SearchCase> {
    (
        strategies::text(),
        strategies::text(),
        strategies::text(),
        vec(strategies::text(), 0..=2),
        vec(strategies::word(), 0..=3),
    )
        .prop_map(|(title, repository, number, actors, words)| SearchCase {
            title,
            repository,
            number,
            actors,
            words,
        })
}

impl SearchCase {
    fn matches(&self) -> Option<FieldMatches> {
        let actors: Vec<_> = self.actors.iter().map(String::as_str).collect();
        let fields = SearchableFields {
            title: &self.title,
            repository: &self.repository,
            number: &self.number,
            actor_names: &actors,
        };
        match_fields(&fields, &SearchQuery::parse(&self.words.join(" ")))
    }

    fn texts(&self) -> impl Iterator<Item = &str> {
        [&self.title, &self.repository, &self.number]
            .into_iter()
            .chain(&self.actors)
            .map(String::as_str)
    }
}

fn ranges(matches: &FieldMatches) -> impl Iterator<Item = &[Range<usize>]> {
    [&matches.title, &matches.repository, &matches.number]
        .into_iter()
        .chain(&matches.actor_names)
        .map(|field| field.ranges())
}

fn folded(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .collect::<String>()
        .replace('ς', "σ")
}

proptest! {
    #![proptest_config(strategies::config())]

    #[test]
    fn search_ranges_slice_their_text(case in search_case()) {
        if let Some(matches) = case.matches() {
            prop_assert_eq!(matches.actor_names.len(), case.actors.len());
            for (text, highlights) in case.texts().zip(ranges(&matches)) {
                for range in highlights {
                    prop_assert!(text.get(range.clone()).is_some());
                    prop_assert!(!range.is_empty());
                }
            }
        }
    }

    #[test]
    fn search_ranges_are_sorted_and_merged(case in search_case()) {
        if let Some(matches) = case.matches() {
            for highlights in ranges(&matches) {
                for pair in highlights.windows(2) {
                    prop_assert!(pair[0].end < pair[1].start);
                }
            }
        }
    }

    #[test]
    fn search_matches_exactly_when_every_word_is_found(case in search_case()) {
        let texts: Vec<_> = case.texts().map(folded).collect();
        let expected = case.words.iter().map(|word| folded(word))
            .all(|word| texts.iter().any(|text| text.contains(&word)));
        prop_assert_eq!(case.matches().is_some(), expected);
    }

    #[test]
    fn any_substring_of_a_field_matches(case in search_case()) {
        let title = &case.title;
        prop_assume!(!title.is_empty());
        let actors: Vec<_> = case.actors.iter().map(String::as_str).collect();
        let fields = SearchableFields {
            title,
            repository: &case.repository,
            number: &case.number,
            actor_names: &actors,
        };
        for word in title.split_whitespace() {
            for (start, _) in word.char_indices() {
                for (offset, ch) in word[start..].char_indices() {
                    let query = &word[start..start + offset + ch.len_utf8()];
                    let matches = match_fields(&fields, &SearchQuery::parse(query));
                    prop_assert!(matches.is_some_and(|m| !m.title.ranges().is_empty()), "{:?}", query);
                }
            }
        }
    }
}
