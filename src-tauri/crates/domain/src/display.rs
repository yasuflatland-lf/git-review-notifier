use crate::{
    attention::{Action, AttentionCategory, ReviewRequestTarget},
    error::ValueError,
    grouping::{Group, Sequence},
    identity::{Actor, PullRequestRef, RepositoryName},
    merge_readiness::MergeReadiness,
    open_target::OpenTarget,
    time::Timestamp,
};
use std::ops::Range;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayTree {
    sections: Vec<Section>,
    match_count: Option<u32>,
}

impl DisplayTree {
    pub fn new(sections: Vec<Section>, match_count: Option<u32>) -> Self {
        Self {
            sections,
            match_count,
        }
    }

    pub fn sections(&self) -> &[Section] {
        &self.sections
    }

    pub fn match_count(&self) -> Option<u32> {
        self.match_count
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    key: SectionKey,
    count: u32,
    muted: bool,
    collapsed: bool,
    entries: Vec<Entry>,
}

impl Section {
    pub fn new(
        key: SectionKey,
        count: u32,
        muted: bool,
        collapsed: bool,
        entries: Vec<Entry>,
    ) -> Self {
        Self {
            key,
            count,
            muted,
            collapsed,
            entries,
        }
    }

    pub fn key(&self) -> &SectionKey {
        &self.key
    }

    pub fn count(&self) -> u32 {
        self.count
    }

    pub fn muted(&self) -> bool {
        self.muted
    }

    pub fn collapsed(&self) -> bool {
        self.collapsed
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SectionKey {
    Category(AttentionCategory),
    Repository(RepositoryName),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    Row(Box<Row>),
    Group(Group),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Emphasis {
    Normal,
    Quiet,
    Dimmed,
}

/// Matches are half-open byte ranges into the UTF-8 text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkedText {
    text: String,
    ranges: Vec<Range<usize>>,
}

impl MarkedText {
    pub fn new(text: String, ranges: Vec<Range<usize>>) -> Result<Self, ValueError> {
        if ranges.iter().any(|range| text.get(range.clone()).is_none()) {
            return Err(ValueError::InvalidTextRange);
        }
        Ok(Self { text, ranges })
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn ranges(&self) -> &[Range<usize>] {
        &self.ranges
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pull_request: PullRequestRef,
    title: MarkedText,
    reference: MarkedText,
    emphasis: Emphasis,
    new_activity: bool,
    muted: bool,
    target: OpenTarget,
    viewer_authored: bool,
    sequence: Option<Sequence>,
    actor_lines: Vec<ActorLine>,
    status_line: Option<StatusLine>,
}

impl Row {
    pub fn new(
        pull_request: PullRequestRef,
        title: MarkedText,
        reference: MarkedText,
        emphasis: Emphasis,
        new_activity: bool,
        muted: bool,
        target: OpenTarget,
    ) -> Self {
        Self {
            pull_request,
            title,
            reference,
            emphasis,
            new_activity,
            muted,
            target,
            viewer_authored: false,
            sequence: Default::default(),
            actor_lines: Default::default(),
            status_line: Default::default(),
        }
    }

    pub fn with_viewer_authored(self, viewer_authored: bool) -> Self {
        Self {
            viewer_authored,
            ..self
        }
    }

    pub fn viewer_authored(&self) -> bool {
        self.viewer_authored
    }

    pub fn with_sequence(self, sequence: Option<Sequence>) -> Self {
        Self { sequence, ..self }
    }

    pub fn with_actor_lines(self, actor_lines: Vec<ActorLine>) -> Self {
        Self {
            actor_lines,
            ..self
        }
    }

    pub fn with_status_line(self, status_line: Option<StatusLine>) -> Self {
        Self {
            status_line,
            ..self
        }
    }

    pub fn pull_request(&self) -> &PullRequestRef {
        &self.pull_request
    }

    pub fn title(&self) -> &MarkedText {
        &self.title
    }

    pub fn reference(&self) -> &MarkedText {
        &self.reference
    }

    pub fn emphasis(&self) -> Emphasis {
        self.emphasis
    }

    pub fn new_activity(&self) -> bool {
        self.new_activity
    }

    pub fn muted(&self) -> bool {
        self.muted
    }

    pub fn target(&self) -> &OpenTarget {
        &self.target
    }

    pub fn sequence(&self) -> Option<Sequence> {
        self.sequence
    }

    pub fn actor_lines(&self) -> &[ActorLine] {
        &self.actor_lines
    }

    pub fn status_line(&self) -> Option<&StatusLine> {
        self.status_line.as_ref()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActorLine {
    actors: Vec<(Actor, MarkedText)>,
    action: Action,
    review_request_target: Option<ReviewRequestTarget>,
    unanswered_comments: u32,
    excerpt: Option<String>,
    time: Timestamp,
    target: OpenTarget,
}

impl ActorLine {
    pub fn new(
        actors: Vec<(Actor, MarkedText)>,
        action: Action,
        review_request_target: Option<ReviewRequestTarget>,
        unanswered_comments: u32,
        excerpt: Option<String>,
        time: Timestamp,
        target: OpenTarget,
    ) -> Result<Self, ValueError> {
        if actors.is_empty() {
            return Err(ValueError::EmptyActorLine);
        }
        if actors.len() > 1 && action != Action::Approved {
            return Err(ValueError::MultipleActorsWithoutApproval);
        }
        Ok(Self {
            actors,
            action,
            review_request_target,
            unanswered_comments,
            excerpt,
            time,
            target,
        })
    }

    pub fn actors(&self) -> &[(Actor, MarkedText)] {
        &self.actors
    }

    pub fn action(&self) -> Action {
        self.action
    }

    pub fn review_request_target(&self) -> Option<ReviewRequestTarget> {
        self.review_request_target
    }

    pub fn unanswered_comments(&self) -> u32 {
        self.unanswered_comments
    }

    pub fn excerpt(&self) -> Option<&str> {
        self.excerpt.as_deref()
    }

    pub fn time(&self) -> Timestamp {
        self.time
    }

    pub fn target(&self) -> &OpenTarget {
        &self.target
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusLine {
    readiness: MergeReadiness,
    target: OpenTarget,
}

impl StatusLine {
    pub fn new(readiness: MergeReadiness, target: OpenTarget) -> Self {
        Self { readiness, target }
    }

    pub fn readiness(&self) -> &MergeReadiness {
        &self.readiness
    }

    pub fn target(&self) -> &OpenTarget {
        &self.target
    }
}
