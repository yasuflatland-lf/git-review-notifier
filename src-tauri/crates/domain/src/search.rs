use crate::marked_text::MarkedText;
use std::ops::Range;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchQuery {
    words: Vec<String>,
}

impl SearchQuery {
    /// The query that filters nothing. Equal to `SearchQuery::parse("")`.
    pub fn empty() -> Self {
        Self { words: Vec::new() }
    }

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldMatches {
    pub title: MarkedText,
    pub repository: MarkedText,
    pub number: MarkedText,
    /// In the order of `SearchableFields::actor_names`.
    pub actor_names: Vec<MarkedText>,
}

pub fn match_fields(fields: &SearchableFields<'_>, query: &SearchQuery) -> Option<FieldMatches> {
    let mut matcher = Matcher::new(query);
    let matches = FieldMatches {
        title: matcher.mark(fields.title)?,
        repository: matcher.mark(fields.repository)?,
        number: matcher.mark(fields.number)?,
        actor_names: fields
            .actor_names
            .iter()
            .map(|name| matcher.mark(name))
            .collect::<Option<_>>()?,
    };
    matcher.found_every_word().then_some(matches)
}

/// `text` with the query's matches marked, or nothing when a query word is missing from it.
pub fn match_text(text: &str, query: &SearchQuery) -> Option<MarkedText> {
    let mut matcher = Matcher::new(query);
    let marked = matcher.mark(text)?;
    matcher.found_every_word().then_some(marked)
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

    fn mark(&mut self, text: &str) -> Option<MarkedText> {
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
        MarkedText::new(text.into(), ranges).ok()
    }

    fn found_every_word(&self) -> bool {
        self.found.iter().all(|&seen| seen)
    }
}

#[cfg(test)]
mod tests {
    use super::SearchQuery;

    #[test]
    fn empty_equals_parsing_nothing() {
        assert_eq!(SearchQuery::empty(), SearchQuery::parse(""));
    }
}
