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
    pub repository: &'a str,
    pub number: &'a str,
    pub actor_names: &'a [&'a str],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldMatches {
    pub title: Vec<Range<usize>>,
    pub repository: Vec<Range<usize>>,
    pub number: Vec<Range<usize>>,
    pub actor_names: Vec<Vec<Range<usize>>>,
}

pub fn match_fields(fields: &SearchableFields<'_>, query: &SearchQuery) -> Option<FieldMatches> {
    let mut matches = FieldMatches {
        title: Vec::new(),
        repository: Vec::new(),
        number: Vec::new(),
        actor_names: vec![Vec::new(); fields.actor_names.len()],
    };
    let fixed = [
        (fields.title, &mut matches.title),
        (fields.repository, &mut matches.repository),
        (fields.number, &mut matches.number),
    ];
    let actors = fields
        .actor_names
        .iter()
        .copied()
        .zip(&mut matches.actor_names);
    match_all(fixed.into_iter().chain(actors), query)?;
    Some(matches)
}

pub fn match_repository(name: &RepositoryName, query: &SearchQuery) -> Option<Vec<Range<usize>>> {
    let repository = format!("{}/{}", name.owner(), name.name());
    let mut ranges = Vec::new();
    match_all([(repository.as_str(), &mut ranges)], query)?;
    Some(ranges)
}

fn fold(c: char) -> impl Iterator<Item = char> {
    // Whole-word lowercasing in SearchQuery can produce a final sigma.
    c.to_lowercase().map(|ch| if ch == 'ς' { 'σ' } else { ch })
}

fn match_all<'a>(
    fields: impl IntoIterator<Item = (&'a str, &'a mut Vec<Range<usize>>)>,
    query: &SearchQuery,
) -> Option<()> {
    if query.is_empty() {
        return Some(());
    }
    let words: Vec<Vec<char>> = query
        .words()
        .iter()
        .map(|word| word.chars().flat_map(fold).collect())
        .collect();
    let mut found = vec![false; words.len()];

    for (text, ranges) in fields {
        let (chars, origins): (Vec<_>, Vec<_>) = text
            .char_indices()
            .flat_map(|(start, c)| fold(c).map(move |ch| (ch, start..start + c.len_utf8())))
            .unzip();

        // Visit every start in order so even self-overlapping matches merge as we go.
        for start in 0..chars.len() {
            for (word, seen) in words.iter().zip(&mut found) {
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
    }
    found.into_iter().all(|seen| seen).then_some(())
}
