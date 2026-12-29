use crate::{display::Row, error::ValueError};
use std::collections::BTreeSet;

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    key: GroupKey,
    rows: Vec<Row>,
    collapsed: bool,
}

impl Group {
    pub fn new(key: GroupKey, rows: Vec<Row>, collapsed: bool) -> Result<Self, ValueError> {
        if rows.len() < 2 {
            return Err(ValueError::GroupTooSmall);
        }
        let references: BTreeSet<_> = rows.iter().map(Row::pull_request).collect();
        if references.len() != rows.len() {
            return Err(ValueError::DuplicatePullRequest);
        }
        Ok(Self {
            key,
            rows,
            collapsed,
        })
    }

    pub fn key(&self) -> &GroupKey {
        &self.key
    }

    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    pub fn collapsed(&self) -> bool {
        self.collapsed
    }
}
