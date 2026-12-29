use std::ops::Range;

use crate::identity::RepositoryName;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchQuery {
    words: Vec<String>,
}

impl SearchQuery {
    pub fn parse(text: &str) -> Self {
        Self {
            words: text.split_whitespace().map(str::to_lowercase).collect(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }

    pub fn words(&self) -> &[String] {
        &self.words
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SearchableFields<'a> {
    pub title: &'a str,
    /// "owner/name"
    pub repository: &'a str,
    /// "#1412"
    pub number: &'a str,
    pub actor_names: &'a [&'a str],
}

/// Sorted, merged byte ranges into each input string; actor_names follows the input order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldMatches {
    pub title: Vec<Range<usize>>,
    pub repository: Vec<Range<usize>>,
    pub number: Vec<Range<usize>>,
    pub actor_names: Vec<Vec<Range<usize>>>,
}

pub fn match_fields(fields: &SearchableFields<'_>, query: &SearchQuery) -> Option<FieldMatches> {
    let mut matcher = Matcher::new(query);
    let matches = FieldMatches {
        title: matcher.mark(fields.title),
        repository: matcher.mark(fields.repository),
        number: matcher.mark(fields.number),
        actor_names: fields
            .actor_names
            .iter()
            .map(|name| matcher.mark(name))
            .collect(),
    };
    matcher.found_every_word().then_some(matches)
}

/// Ranges index into "{owner}/{name}".
pub fn match_repository(name: &RepositoryName, query: &SearchQuery) -> Option<Vec<Range<usize>>> {
    let mut matcher = Matcher::new(query);
    let ranges = matcher.mark(&format!("{}/{}", name.owner(), name.name()));
    matcher.found_every_word().then_some(ranges)
}

fn fold(c: char) -> impl Iterator<Item = char> {
    // Whole-word lowercasing in SearchQuery can produce a final sigma.
    c.to_lowercase().map(|ch| if ch == 'ς' { 'σ' } else { ch })
}

struct Matcher {
    words: Vec<Vec<char>>,
    found: Vec<bool>,
}

impl Matcher {
    fn new(query: &SearchQuery) -> Self {
        let words: Vec<Vec<char>> = query
            .words()
            .iter()
            .map(|word| word.chars().flat_map(fold).collect())
            .collect();
        let found = vec![false; words.len()];
        Self { words, found }
    }

    fn mark(&mut self, text: &str) -> Vec<Range<usize>> {
        let mut ranges: Vec<Range<usize>> = Vec::new();
        let (chars, origins): (Vec<_>, Vec<_>) = text
            .char_indices()
            .flat_map(|(start, c)| fold(c).map(move |ch| (ch, start..start + c.len_utf8())))
            .unzip();

        // Visit every start in order so even self-overlapping matches merge as we go.
        for start in 0..chars.len() {
            for (word, seen) in self.words.iter().zip(&mut self.found) {
                if !chars[start..].starts_with(word) {
                    continue;
                }
                *seen = true;
                let from = origins[start].start;
                let end = origins[start + word.len() - 1].end;
                if let Some(last) = ranges.last_mut().filter(|last| from <= last.end) {
                    last.end = last.end.max(end);
                } else {
                    ranges.push(from..end);
                }
            }
        }
        ranges
    }

    fn found_every_word(&self) -> bool {
        self.found.iter().all(|&seen| seen)
    }
}
