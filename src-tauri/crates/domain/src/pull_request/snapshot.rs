use super::{
    PullRequestError,
    comment::{Comment, CommentId, DiscussionCounts, ReviewThread},
    merge_inputs::MergeInputs,
    review::{ReviewId, ReviewOpinion, ReviewRequestTarget},
};
use crate::{
    identity::{Actor, PullRequestRef, Viewer},
    open_target::OpenTarget,
    time::Timestamp,
};
use std::collections::{BTreeMap, BTreeSet};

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
    ) -> Result<Self, PullRequestError> {
        let mut pull_requests = BTreeMap::new();
        for request in requests {
            if pull_requests
                .insert(request.reference.clone(), request)
                .is_some()
            {
                return Err(PullRequestError::DuplicatePullRequest);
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
