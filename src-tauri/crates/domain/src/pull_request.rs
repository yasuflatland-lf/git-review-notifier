use crate::{
    error::ValueError,
    identity::{Actor, Login, PullRequestRef, Viewer},
    open_target::OpenTarget,
    time::Timestamp,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReviewId {
    value: String,
}

impl ReviewId {
    pub fn new(value: String) -> Self {
        Self { value }
    }

    pub fn value(&self) -> &str {
        &self.value
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CommentId {
    value: String,
}

impl CommentId {
    pub fn new(value: String) -> Self {
        Self { value }
    }

    pub fn value(&self) -> &str {
        &self.value
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReviewRequestTarget {
    Me,
    Team,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReviewVerdict {
    Approved,
    ChangesRequested,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewOpinion {
    id: ReviewId,
    reviewer: Actor,
    verdict: ReviewVerdict,
    time: Timestamp,
    target: OpenTarget,
}

impl ReviewOpinion {
    pub fn new(
        id: ReviewId,
        reviewer: Actor,
        verdict: ReviewVerdict,
        time: Timestamp,
        target: OpenTarget,
    ) -> Self {
        Self {
            id,
            reviewer,
            verdict,
            time,
            target,
        }
    }

    pub fn id(&self) -> &ReviewId {
        &self.id
    }

    pub fn reviewer(&self) -> &Actor {
        &self.reviewer
    }

    pub fn verdict(&self) -> ReviewVerdict {
        self.verdict
    }

    pub fn time(&self) -> Timestamp {
        self.time
    }

    pub fn target(&self) -> &OpenTarget {
        &self.target
    }
}

/// One line from the start of a comment: whitespace runs collapsed to single spaces,
/// no leading or trailing whitespace, at most 200 characters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Excerpt(String);

impl Excerpt {
    pub const MAX_CHARS: usize = 200;

    /// Builds the excerpt of `text`. Every input gives an excerpt, and an excerpt's own text
    /// gives the same excerpt back.
    pub fn new(text: &str) -> Self {
        let mut line: String = text
            .split_whitespace()
            .flat_map(|word| word.chars().chain([' ']))
            .take(Self::MAX_CHARS)
            .collect();
        line.truncate(line.trim_end().len());
        Self(line)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Comment {
    id: CommentId,
    author: Actor,
    time: Timestamp,
    excerpt: Excerpt,
    target: OpenTarget,
}

impl Comment {
    pub fn new(
        id: CommentId,
        author: Actor,
        time: Timestamp,
        excerpt: Excerpt,
        target: OpenTarget,
    ) -> Self {
        Self {
            id,
            author,
            time,
            excerpt,
            target,
        }
    }

    pub fn id(&self) -> &CommentId {
        &self.id
    }

    pub fn author(&self) -> &Actor {
        &self.author
    }

    pub fn time(&self) -> Timestamp {
        self.time
    }

    pub fn excerpt(&self) -> &Excerpt {
        &self.excerpt
    }

    pub fn target(&self) -> &OpenTarget {
        &self.target
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommittedViaWeb {
    Yes,
    No,
}

impl From<bool> for CommittedViaWeb {
    fn from(value: bool) -> Self {
        if value { Self::Yes } else { Self::No }
    }
}

impl CommittedViaWeb {
    pub fn is_yes(self) -> bool {
        self == Self::Yes
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MergeCommit {
    Yes,
    No,
}

impl From<bool> for MergeCommit {
    fn from(value: bool) -> Self {
        if value { Self::Yes } else { Self::No }
    }
}

impl MergeCommit {
    pub fn is_yes(self) -> bool {
        self == Self::Yes
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BranchCommit {
    author: Option<Login>,
    committer: Option<Login>,
    via_web: CommittedViaWeb,
    merge: MergeCommit,
    committed_at: Timestamp,
}

impl BranchCommit {
    pub fn new(
        author: Option<Login>,
        committer: Option<Login>,
        via_web: CommittedViaWeb,
        merge: MergeCommit,
        committed_at: Timestamp,
    ) -> Self {
        Self {
            author,
            committer,
            via_web,
            merge,
            committed_at,
        }
    }

    pub fn author(&self) -> Option<&Login> {
        self.author.as_ref()
    }

    pub fn committer(&self) -> Option<&Login> {
        self.committer.as_ref()
    }

    pub fn via_web(&self) -> CommittedViaWeb {
        self.via_web
    }

    pub fn merge(&self) -> MergeCommit {
        self.merge
    }

    pub fn committed_at(&self) -> Timestamp {
        self.committed_at
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewerTookPart {
    Yes,
    No,
}

impl From<bool> for ViewerTookPart {
    fn from(value: bool) -> Self {
        if value { Self::Yes } else { Self::No }
    }
}

impl ViewerTookPart {
    pub fn is_yes(self) -> bool {
        self == Self::Yes
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommentState {
    Submitted,
    Pending,
}

/// The comment a thread reply points to through `replyTo`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThreadStart {
    author: Option<Login>,
    state: CommentState,
}

impl ThreadStart {
    pub fn new(author: Option<Login>, state: CommentState) -> Self {
        Self { author, state }
    }
}

/// What the thread rules read from one fetched thread comment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThreadComment {
    id: CommentId,
    author: Option<Login>,
    state: CommentState,
    start: Option<ThreadStart>,
}

impl ThreadComment {
    pub fn new(
        id: CommentId,
        author: Option<Login>,
        state: CommentState,
        start: Option<ThreadStart>,
    ) -> Self {
        Self {
            id,
            author,
            state,
            start,
        }
    }

    pub fn id(&self) -> &CommentId {
        &self.id
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThreadSelection {
    last: usize,
    viewer_took_part: ViewerTookPart,
}

impl ThreadSelection {
    /// Position of the last submitted comment in the slice given to `ReviewThread::select`.
    pub fn last(&self) -> usize {
        self.last
    }

    pub fn viewer_took_part(&self) -> ViewerTookPart {
        self.viewer_took_part
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewThread {
    last_comment: Comment,
    viewer_took_part: ViewerTookPart,
}

impl ReviewThread {
    /// `None` when no comment is submitted. `comments` are oldest first.
    pub fn select(comments: &[ThreadComment], viewer: &Viewer) -> Option<ThreadSelection> {
        let last = comments
            .iter()
            .rposition(|c| c.state == CommentState::Submitted)?;
        let by_viewer = |author: &Option<Login>, state| {
            state == CommentState::Submitted && author.as_ref() == Some(viewer.account().login())
        };
        let participated = comments.iter().any(|c| {
            by_viewer(&c.author, c.state)
                || c.start
                    .as_ref()
                    .is_some_and(|start| by_viewer(&start.author, start.state))
        });
        Some(ThreadSelection {
            last,
            viewer_took_part: participated.into(),
        })
    }

    pub fn new(last_comment: Comment, viewer_took_part: ViewerTookPart) -> Self {
        Self {
            last_comment,
            viewer_took_part,
        }
    }

    pub fn last_comment(&self) -> &Comment {
        &self.last_comment
    }

    pub fn viewer_took_part(&self) -> bool {
        self.viewer_took_part.is_yes()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConflictState {
    Mergeable,
    Conflicting,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MergeState {
    Clean,
    HasHooks,
    Unstable,
    Blocked,
    Behind,
    Dirty,
    Draft,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReviewDecision {
    Approved,
    ChangesRequested,
    ReviewRequired,
}

/// GitHub's `StatusState`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusState {
    Error,
    Expected,
    Failure,
    Pending,
    Success,
}

impl StatusState {
    pub fn is_failing(self) -> bool {
        matches!(self, Self::Error | Self::Failure)
    }

    pub fn is_pending(self) -> bool {
        matches!(self, Self::Expected | Self::Pending)
    }
}

/// GitHub's `CheckConclusionState` values the app knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckRunConclusion {
    ActionRequired,
    Cancelled,
    Failure,
    Neutral,
    Skipped,
    Stale,
    StartupFailure,
    Success,
    TimedOut,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckResult {
    /// A check run. `None` while it has no conclusion.
    Run(Option<CheckRunConclusion>),
    Status(StatusState),
}

impl CheckResult {
    /// `ActionRequired`, `Cancelled`, `Failure`, `Stale`, `StartupFailure` and `TimedOut` runs,
    /// and statuses for which `is_failing` holds.
    pub fn is_failure(self) -> bool {
        use CheckRunConclusion::*;
        match self {
            Self::Run(Some(
                ActionRequired | Cancelled | Failure | Stale | StartupFailure | TimedOut,
            )) => true,
            Self::Run(None | Some(Neutral | Skipped | Success)) => false,
            Self::Status(state) => state.is_failing(),
        }
    }
}

/// One check as fetched, before the failed ones are picked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FetchedCheck {
    name: String,
    result: CheckResult,
    target: Option<OpenTarget>,
}

impl FetchedCheck {
    pub fn new(name: String, result: CheckResult, target: Option<OpenTarget>) -> Self {
        Self {
            name,
            result,
            target,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FailedCheck {
    name: String,
    target: OpenTarget,
}

impl FailedCheck {
    pub fn new(name: String, target: OpenTarget) -> Result<Self, ValueError> {
        if name.is_empty() {
            return Err(ValueError::EmptyCheckName);
        }
        Ok(Self { name, target })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn target(&self) -> &OpenTarget {
        &self.target
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FailedChecks {
    items: Vec<FailedCheck>,
}

const LISTED_CHECK_LIMIT: usize = 3;

impl FailedChecks {
    /// Keeps failures in order. A check without its own target opens the checks tab.
    /// Returns `EmptyFailedChecks` if none failed, `EmptyCheckName` for a nameless failure,
    /// or the error from `checks_tab`.
    pub fn from_fetched(
        checks: Vec<FetchedCheck>,
        pull_request: &OpenTarget,
    ) -> Result<Self, ValueError> {
        let mut failed = Vec::new();
        for check in checks {
            if check.result.is_failure() {
                let target = match check.target {
                    Some(target) => target,
                    None => pull_request.checks_tab()?,
                };
                failed.push(FailedCheck::new(check.name, target)?);
            }
        }
        Self::new(failed)
    }

    pub fn new(items: Vec<FailedCheck>) -> Result<Self, ValueError> {
        if items.is_empty() {
            return Err(ValueError::EmptyFailedChecks);
        }
        Ok(Self { items })
    }

    pub fn items(&self) -> &[FailedCheck] {
        &self.items
    }

    /// The checks a status line names, the first three at most, and how many others failed.
    pub fn listed(&self) -> (&[FailedCheck], u32) {
        let (named, others) = self
            .items
            .split_at(self.items.len().min(LISTED_CHECK_LIMIT));
        (named, others.len() as u32)
    }

    /// The check a failed-checks blocker opens.
    pub fn first(&self) -> &FailedCheck {
        &self.items[0]
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckRollup {
    None,
    Passing,
    Pending,
    Failing(FailedChecks),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MergeInputs {
    conflict_state: ConflictState,
    merge_state: MergeState,
    review_decision: Option<ReviewDecision>,
    check_rollup: CheckRollup,
}

impl MergeInputs {
    pub fn new(
        conflict_state: ConflictState,
        merge_state: MergeState,
        review_decision: Option<ReviewDecision>,
        check_rollup: CheckRollup,
    ) -> Self {
        Self {
            conflict_state,
            merge_state,
            review_decision,
            check_rollup,
        }
    }

    pub fn conflict_state(&self) -> ConflictState {
        self.conflict_state
    }

    pub fn merge_state(&self) -> MergeState {
        self.merge_state
    }

    pub fn review_decision(&self) -> Option<ReviewDecision> {
        self.review_decision
    }

    pub fn check_rollup(&self) -> &CheckRollup {
        &self.check_rollup
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DiscussionCounts {
    comments: u32,
    unresolved_threads: u32,
}

impl DiscussionCounts {
    pub fn new(comments: u32, unresolved_threads: u32) -> Self {
        Self {
            comments,
            unresolved_threads,
        }
    }

    pub fn comments(&self) -> u32 {
        self.comments
    }

    pub fn unresolved_threads(&self) -> u32 {
        self.unresolved_threads
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PullRequestSnapshot {
    reference: PullRequestRef,
    title: String,
    target: OpenTarget,
    author: Actor,
    draft: bool,
    discussion_counts: Option<DiscussionCounts>,
    updated_at: Timestamp,
    merge_inputs: MergeInputs,
    review_requests: Vec<ReviewRequestTarget>,
    opinions: Vec<ReviewOpinion>,
    unresolved_threads: Vec<ReviewThread>,
    top_level_comments: Vec<Comment>,
    viewer_latest_review: Option<Timestamp>,
    latest_viewer_push: Option<Timestamp>,
    seen_comments: BTreeSet<CommentId>,
    seen_reviews: BTreeSet<ReviewId>,
}

impl PullRequestSnapshot {
    pub fn new(
        reference: PullRequestRef,
        title: String,
        target: OpenTarget,
        author: Actor,
        draft: bool,
        updated_at: Timestamp,
        merge_inputs: MergeInputs,
    ) -> Self {
        Self {
            reference,
            title,
            target,
            author,
            draft,
            discussion_counts: None,
            updated_at,
            merge_inputs,
            review_requests: Default::default(),
            opinions: Default::default(),
            unresolved_threads: Default::default(),
            top_level_comments: Default::default(),
            viewer_latest_review: None,
            latest_viewer_push: Default::default(),
            seen_comments: Default::default(),
            seen_reviews: Default::default(),
        }
    }

    pub fn with_discussion_counts(self, counts: DiscussionCounts) -> Self {
        Self {
            discussion_counts: Some(counts),
            ..self
        }
    }

    pub fn discussion_counts(&self) -> Option<DiscussionCounts> {
        self.discussion_counts
    }

    pub fn with_reviews(
        self,
        review_requests: Vec<ReviewRequestTarget>,
        opinions: Vec<ReviewOpinion>,
    ) -> Self {
        Self {
            review_requests,
            opinions,
            ..self
        }
    }

    pub fn with_comments(
        self,
        unresolved_threads: Vec<ReviewThread>,
        top_level_comments: Vec<Comment>,
    ) -> Self {
        Self {
            unresolved_threads,
            top_level_comments,
            ..self
        }
    }

    pub fn with_viewer_latest_review(self, at: Option<Timestamp>) -> Self {
        Self {
            viewer_latest_review: at,
            ..self
        }
    }

    pub fn with_latest_viewer_push(self, latest_viewer_push: Option<Timestamp>) -> Self {
        Self {
            latest_viewer_push,
            ..self
        }
    }

    /// Carries forward previously seen identifiers and adds the selected thread
    /// comments, this entry's top-level comments and its opinions.
    pub fn with_seen_since(
        self,
        previous: Option<&PullRequestSnapshot>,
        thread_comments: impl IntoIterator<Item = CommentId>,
    ) -> Self {
        let (mut comments, mut reviews) = previous
            .map(|old| (old.seen_comments.clone(), old.seen_reviews.clone()))
            .unwrap_or_default();
        comments.extend(thread_comments);
        comments.extend(self.top_level_comments.iter().map(|c| c.id().clone()));
        reviews.extend(self.opinions.iter().map(|r| r.id().clone()));
        self.with_seen_ids(comments, reviews)
    }

    pub fn with_seen_ids(
        self,
        seen_comments: BTreeSet<CommentId>,
        seen_reviews: BTreeSet<ReviewId>,
    ) -> Self {
        Self {
            seen_comments,
            seen_reviews,
            ..self
        }
    }

    pub fn reference(&self) -> &PullRequestRef {
        &self.reference
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn target(&self) -> &OpenTarget {
        &self.target
    }

    pub fn author(&self) -> &Actor {
        &self.author
    }

    /// The author, each reviewer with an opinion, and the author of each unresolved thread comment and top-level comment.
    pub fn actors(&self) -> impl Iterator<Item = &Actor> {
        std::iter::once(&self.author)
            .chain(self.opinions.iter().map(ReviewOpinion::reviewer))
            .chain(
                self.unresolved_threads
                    .iter()
                    .map(ReviewThread::last_comment)
                    .chain(&self.top_level_comments)
                    .map(Comment::author),
            )
    }

    pub fn draft(&self) -> bool {
        self.draft
    }

    pub fn updated_at(&self) -> Timestamp {
        self.updated_at
    }

    pub fn merge_inputs(&self) -> &MergeInputs {
        &self.merge_inputs
    }

    pub fn review_requests(&self) -> &[ReviewRequestTarget] {
        &self.review_requests
    }

    pub fn opinions(&self) -> &[ReviewOpinion] {
        &self.opinions
    }

    pub fn unresolved_threads(&self) -> &[ReviewThread] {
        &self.unresolved_threads
    }

    pub fn top_level_comments(&self) -> &[Comment] {
        &self.top_level_comments
    }

    pub fn viewer_latest_review(&self) -> Option<Timestamp> {
        self.viewer_latest_review
    }

    pub fn latest_viewer_push(&self) -> Option<Timestamp> {
        self.latest_viewer_push
    }

    pub fn seen_comments(&self) -> &BTreeSet<CommentId> {
        &self.seen_comments
    }

    pub fn seen_reviews(&self) -> &BTreeSet<ReviewId> {
        &self.seen_reviews
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    fetched_at: Timestamp,
    viewer: Viewer,
    pull_requests: BTreeMap<PullRequestRef, PullRequestSnapshot>,
}

impl Snapshot {
    pub fn new(
        fetched_at: Timestamp,
        viewer: Viewer,
        requests: Vec<PullRequestSnapshot>,
    ) -> Result<Self, ValueError> {
        let mut pull_requests = BTreeMap::new();
        for request in requests {
            if pull_requests
                .insert(request.reference.clone(), request)
                .is_some()
            {
                return Err(ValueError::DuplicatePullRequest);
            }
        }
        Ok(Self {
            fetched_at,
            viewer,
            pull_requests,
        })
    }

    pub fn fetched_at(&self) -> Timestamp {
        self.fetched_at
    }

    pub fn viewer(&self) -> &Viewer {
        &self.viewer
    }

    pub fn pull_requests(&self) -> &BTreeMap<PullRequestRef, PullRequestSnapshot> {
        &self.pull_requests
    }
}
