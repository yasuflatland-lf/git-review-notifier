mod preview;
mod progress;
mod template;

pub use preview::{PatternPreview, PreviewGroup, PreviewMember, preview};
pub use progress::{ProgressKind, SeriesProgress, SeriesProgressIndex, series_progress};
pub use template::{PatternTemplate, Slot, TemplateError, TitleMatch};

use std::{
    cmp::Ordering,
    collections::{BTreeMap, HashSet},
};

use crate::{identity::PullRequestRef, pull_request::Snapshot};

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum GroupingError {
    #[error("empty group key")]
    EmptyGroupKey,
    #[error("sequence position must be positive")]
    ZeroPosition,
    #[error("sequence position exceeds length")]
    PositionPastLength,
    #[error("series total must be positive")]
    EmptySeries,
    #[error("done count exceeds series total")]
    DonePastTotal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatternKind {
    FillInTemplate,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PatternRule {
    kind: PatternKind,
    text: String,
    enabled: bool,
    template: Result<PatternTemplate, TemplateError>,
}

impl PatternRule {
    /// Parses `text` as `kind` and keeps either the template or its error.
    pub fn new(kind: PatternKind, text: String, enabled: bool) -> Self {
        let template = match kind {
            PatternKind::FillInTemplate => PatternTemplate::parse(&text),
        };
        Self {
            kind,
            text,
            enabled,
            template,
        }
    }

    /// The parsed template, or the reason the template is rejected.
    pub fn template(&self) -> Result<&PatternTemplate, &TemplateError> {
        self.template.as_ref()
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
                rule.template().map_err(|error| PatternError {
                    index,
                    error: error.clone(),
                })?;
            }
        }
        Ok(Self { rules })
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
    pub fn new(name: String) -> Result<Self, GroupingError> {
        if name.is_empty() {
            return Err(GroupingError::EmptyGroupKey);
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
    pub fn new(position: u32, length: Option<u32>) -> Result<Self, GroupingError> {
        if position == 0 {
            return Err(GroupingError::ZeroPosition);
        }
        if length.is_some_and(|n| position > n) {
            return Err(GroupingError::PositionPastLength);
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

pub fn apply_patterns(rules: &[PatternRule], title: &str) -> Option<TitleMatch> {
    rules
        .iter()
        .filter(|rule| rule.enabled())
        .find_map(|rule| rule.template().ok()?.match_title(title))
}

/// The group key of every pull request whose title matches an enabled pattern.
pub fn group_keys(
    rules: &[PatternRule],
    snapshot: &Snapshot,
) -> BTreeMap<PullRequestRef, GroupKey> {
    snapshot
        .pull_requests()
        .iter()
        .filter_map(|(reference, pr)| {
            apply_patterns(rules, pr.title()).map(|matched| (reference.clone(), matched.key))
        })
        .collect()
}
