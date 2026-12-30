use std::{
    cmp::Ordering,
    collections::{BTreeSet, HashMap, HashSet},
    ops::Range,
};

use crate::{
    display::Row,
    error::ValueError,
    identity::{PullRequestRef, RepositoryName},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatternKind {
    FillInTemplate,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PatternRule {
    kind: PatternKind,
    text: String,
    enabled: bool,
}

impl PatternRule {
    pub fn new(kind: PatternKind, text: String, enabled: bool) -> Self {
        Self {
            kind,
            text,
            enabled,
        }
    }

    pub fn parse(&self) -> Result<PatternTemplate, TemplateError> {
        match self.kind {
            PatternKind::FillInTemplate => PatternTemplate::parse(&self.text),
        }
    }

    pub fn kind(&self) -> PatternKind {
        self.kind
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("invalid pattern at index {index}")]
pub struct PatternError {
    pub index: usize,
    #[source]
    pub error: TemplateError,
}

/// A pattern list the viewer may save: every enabled rule has a template that parses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PatternList {
    rules: Vec<PatternRule>,
}

impl PatternList {
    /// Fails on the first enabled rule, from the top, whose template is rejected.
    pub fn new(rules: Vec<PatternRule>) -> Result<Self, PatternError> {
        for (index, rule) in rules.iter().enumerate() {
            if rule.enabled() {
                rule.parse()
                    .map_err(|error| PatternError { index, error })?;
            }
        }
        Ok(Self { rules })
    }

    pub fn rules(&self) -> &[PatternRule] {
        &self.rules
    }

    pub fn into_rules(self) -> Vec<PatternRule> {
        self.rules
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GroupKey {
    name: String,
}

impl GroupKey {
    pub fn new(name: String) -> Result<Self, ValueError> {
        if name.is_empty() {
            return Err(ValueError::EmptyGroupKey);
        }
        Ok(Self { name })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn display(&self) -> &str {
        let mut unpaired = HashSet::new();
        for (open, close) in [('(', ')'), ('[', ']'), ('{', '}'), ('<', '>')] {
            let mut stack = Vec::new();
            for (i, ch) in self.name.char_indices() {
                if ch == open {
                    stack.push(i);
                } else if ch == close && stack.pop().is_none() {
                    unpaired.insert(i);
                }
            }
            unpaired.extend(stack);
        }
        let mut kept = self
            .name
            .char_indices()
            .filter(|(i, _)| !unpaired.contains(i));
        let Some((start, first)) = kept.next() else {
            return "";
        };
        let (last, ch) = kept.next_back().unwrap_or((start, first));
        &self.name[start..last + ch.len_utf8()]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sequence {
    position: u32,
    length: Option<u32>,
}

impl Sequence {
    pub fn new(position: u32, length: Option<u32>) -> Result<Self, ValueError> {
        if position == 0 {
            return Err(ValueError::ZeroPosition);
        }
        if length.is_some_and(|n| position > n) {
            return Err(ValueError::PositionPastLength);
        }
        Ok(Self { position, length })
    }

    pub fn position(&self) -> u32 {
        self.position
    }

    pub fn length(&self) -> Option<u32> {
        self.length
    }
}

/// Orders positions largest first, with missing sequences last.
pub fn sequence_order(left: Option<Sequence>, right: Option<Sequence>) -> Ordering {
    right.map(|s| s.position).cmp(&left.map(|s| s.position))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    key: GroupKey,
    shared_repository: Option<RepositoryName>,
    rows: Vec<Row>,
    collapsed: bool,
}

impl Group {
    pub fn new(
        key: GroupKey,
        shared_repository: Option<RepositoryName>,
        rows: Vec<Row>,
        collapsed: bool,
    ) -> Result<Self, ValueError> {
        if rows.len() < 2 {
            return Err(ValueError::GroupTooSmall);
        }
        let references: BTreeSet<_> = rows.iter().map(Row::pull_request).collect();
        if references.len() != rows.len() {
            return Err(ValueError::DuplicatePullRequest);
        }
        Ok(Self {
            key,
            shared_repository,
            rows,
            collapsed,
        })
    }

    pub(crate) fn filtered(
        key: GroupKey,
        shared_repository: Option<RepositoryName>,
        rows: Vec<Row>,
    ) -> Result<Self, ValueError> {
        if rows.is_empty() {
            return Err(ValueError::GroupTooSmall);
        }
        Ok(Self {
            key,
            shared_repository,
            rows,
            collapsed: false,
        })
    }

    pub fn key(&self) -> &GroupKey {
        &self.key
    }

    pub fn shared_repository(&self) -> Option<&RepositoryName> {
        self.shared_repository.as_ref()
    }

    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    pub fn collapsed(&self) -> bool {
        self.collapsed
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Id,
    N,
    Total,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum TemplateError {
    #[error("missing id slot")]
    MissingId,
    #[error("duplicate slot {0:?}")]
    DuplicateSlot(Slot),
    #[error("total requires a position")]
    TotalWithoutN,
    #[error("expected a literal before the id slot")]
    NothingBeforeId,
    #[error("unknown slot {0:?}")]
    UnknownSlot(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitleMatch {
    pub key: GroupKey,
    pub sequence: Option<Sequence>,
    pub matched: Range<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PatternTemplate {
    tokens: Vec<Token>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Token {
    Literal(char),
    Slot(Slot),
}

fn lex(source: &str) -> impl Iterator<Item = (Result<Token, TemplateError>, Range<usize>)> {
    let mut offset = 0;
    std::iter::from_fn(move || {
        let start = offset;
        let ch = source[start..].chars().next()?;
        offset += ch.len_utf8();
        if ch == '{'
            && let Some(end) = source[offset..].find(['{', '}'])
            && source.as_bytes()[offset + end] == b'}'
        {
            let name = &source[offset..offset + end];
            let slot = match name {
                "id" => Ok(Slot::Id),
                "n" => Ok(Slot::N),
                "total" => Ok(Slot::Total),
                name => Err(TemplateError::UnknownSlot(name.into())),
            };
            offset += end + 1;
            return Some((slot.map(Token::Slot), start..offset));
        }
        Some((Ok(Token::Literal(ch)), start..offset))
    })
}

impl PatternTemplate {
    pub fn slots(source: &str) -> Vec<(Slot, Range<usize>)> {
        lex(source)
            .filter_map(|(token, range)| match token {
                Ok(Token::Slot(slot)) => Some((slot, range)),
                _ => None,
            })
            .collect()
    }

    pub fn parse(source: &str) -> Result<Self, TemplateError> {
        let mut tokens = Vec::new();
        for (token, _) in lex(source) {
            let token = token?;
            if let Token::Slot(slot) = token
                && tokens.contains(&token)
            {
                return Err(TemplateError::DuplicateSlot(slot));
            }
            tokens.push(token);
        }
        let id = tokens
            .iter()
            .position(|&token| token == Token::Slot(Slot::Id))
            .ok_or(TemplateError::MissingId)?;
        if tokens.contains(&Token::Slot(Slot::Total)) && !tokens.contains(&Token::Slot(Slot::N)) {
            return Err(TemplateError::TotalWithoutN);
        }
        if !tokens[..id]
            .iter()
            .any(|token| matches!(token, Token::Literal(_)))
        {
            return Err(TemplateError::NothingBeforeId);
        }
        Ok(Self { tokens })
    }

    pub fn match_title(&self, title: &str) -> Option<TitleMatch> {
        if self.tokens.len() > title.len() {
            return None;
        }
        // Each row holds the best match of a template suffix at each byte boundary.
        // The empty suffix succeeds everywhere. Only two rows are needed.
        let mut suffix: Vec<_> = (0..=title.len())
            .map(|end| {
                Some(Captures {
                    end,
                    ..Default::default()
                })
            })
            .collect();
        let mut current = vec![None; title.len() + 1];
        for &token in self.tokens.iter().rev() {
            current[title.len()] = None;
            let mut longest = None;
            for (start, ch) in title.char_indices().rev() {
                let next = start + ch.len_utf8();
                let repeats = match token {
                    Token::Literal(' ') => ch.is_whitespace(),
                    Token::Slot(_) => ch.is_ascii_digit(),
                    Token::Literal(literal) => {
                        current[start] = if ch == literal { suffix[next] } else { None };
                        continue;
                    }
                };
                // Scanning backward, the first viable split in a run is the greediest.
                if !repeats {
                    longest = None;
                } else if longest.is_none() {
                    longest = suffix[next].map(|captures| (next, captures));
                }
                current[start] = longest.map(|(end, mut captures)| {
                    if let Token::Slot(slot) = token {
                        let digits = &title[start..end];
                        match slot {
                            Slot::Id => captures.key_end = end,
                            Slot::N => captures.position = Some(digits),
                            Slot::Total => captures.length = Some(digits),
                        }
                    }
                    captures
                });
            }
            std::mem::swap(&mut current, &mut suffix);
        }
        let (start, captures) = title
            .char_indices()
            .find_map(|(i, _)| Some((i, suffix[i]?)))?;
        Some(TitleMatch {
            key: GroupKey::new(title[start..captures.key_end].into()).ok()?,
            sequence: captures.sequence(),
            matched: start..captures.end,
        })
    }
}

#[derive(Clone, Copy, Default)]
struct Captures<'a> {
    end: usize,
    key_end: usize,
    position: Option<&'a str>,
    length: Option<&'a str>,
}

impl Captures<'_> {
    fn sequence(&self) -> Option<Sequence> {
        let position = self.position?.parse().ok()?;
        let length = self.length.map(str::parse).transpose().ok()?;
        Sequence::new(position, length).ok()
    }
}

pub fn apply_patterns(rules: &[PatternRule], title: &str) -> Option<TitleMatch> {
    rules
        .iter()
        .filter(|rule| rule.enabled())
        .find_map(|rule| rule.parse().ok()?.match_title(title))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PatternPreview {
    Rejected(TemplateError),
    Result {
        groups: Vec<PreviewGroup>,
        unmatched: u32,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewGroup {
    pub key: GroupKey,
    pub members: Vec<PreviewMember>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewMember {
    pub pull_request: PullRequestRef,
    pub sequence: Option<Sequence>,
    pub matched: Range<usize>,
}

pub fn preview(source: &str, titles: &[(PullRequestRef, String)]) -> PatternPreview {
    let template = match PatternTemplate::parse(source) {
        Ok(template) => template,
        Err(error) => return PatternPreview::Rejected(error),
    };
    let mut groups = Vec::new();
    let mut indices = HashMap::new();
    let mut unmatched = 0;
    for (pull_request, title) in titles {
        let Some(TitleMatch {
            key,
            sequence,
            matched,
        }) = template.match_title(title)
        else {
            unmatched += 1;
            continue;
        };
        let index = *indices.entry(key.clone()).or_insert_with(|| {
            groups.push(PreviewGroup {
                key,
                members: Vec::new(),
            });
            groups.len() - 1
        });
        groups[index].members.push(PreviewMember {
            pull_request: pull_request.clone(),
            sequence,
            matched,
        });
    }
    for group in &mut groups {
        group
            .members
            .sort_by(|left, right| sequence_order(left.sequence, right.sequence));
    }
    PatternPreview::Result { groups, unmatched }
}
