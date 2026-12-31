use crate::{
    identity::{Actor, Host, KnownBots, Login, PullRequestRef, RepositoryName, Viewer},
    merge_readiness::{MergeReadiness, early_blockers},
    pull_request::{
        BranchCommit, Comment, PullRequestSnapshot, ReviewOpinion, ReviewRequestTarget,
        ReviewVerdict,
    },
    time::Timestamp,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum AttentionError {
    #[error("review follow-up cannot be counted")]
    CountedReviewFollowUp,
    #[error("team request cannot be counted")]
    CountedTeamRequest,
    #[error("muted repository cannot be counted")]
    CountedMutedRepository,
    #[error("duplicate muted repository")]
    DuplicateRepository,
}

#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub struct MutedRepositories {
    repositories: BTreeSet<(Host, RepositoryName)>,
}

impl MutedRepositories {
    pub fn new(entries: Vec<(Host, RepositoryName)>) -> Result<Self, AttentionError> {
        let mut repositories = BTreeSet::new();
        for entry in entries {
            if !repositories.insert(entry) {
                return Err(AttentionError::DuplicateRepository);
            }
        }
        Ok(Self { repositories })
    }

    pub fn contains(&self, reference: &PullRequestRef) -> bool {
        self.repositories
            .contains(&(reference.host().clone(), reference.repository().clone()))
    }

    pub fn repositories(&self) -> &BTreeSet<(Host, RepositoryName)> {
        &self.repositories
    }

    /// Returns the set with the repository added. A repository already in the set stays once.
    pub fn with(mut self, host: Host, repository: RepositoryName) -> Self {
        self.repositories.insert((host, repository));
        self
    }

    /// Returns the set without the repository.
    pub fn without(mut self, host: &Host, repository: &RepositoryName) -> Self {
        self.repositories
            .remove(&(host.clone(), repository.clone()));
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    ReviewRequested,
    Replied,
    ChangesRequested,
    Approved,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum AttentionCategory {
    Respond,
    Review,
    Approved,
    ReviewFollowUp,
    TeamRequest,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Counted {
    Yes,
    No,
}

impl From<bool> for Counted {
    fn from(value: bool) -> Self {
        if value { Self::Yes } else { Self::No }
    }
}

impl Counted {
    pub fn is_yes(self) -> bool {
        self == Self::Yes
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Muted {
    Yes,
    No,
}

impl From<bool> for Muted {
    fn from(value: bool) -> Self {
        if value { Self::Yes } else { Self::No }
    }
}

impl Muted {
    pub fn is_yes(self) -> bool {
        self == Self::Yes
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attention {
    category: AttentionCategory,
    counted: Counted,
}

impl Attention {
    pub fn new(
        category: AttentionCategory,
        counted: Counted,
        muted: Muted,
    ) -> Result<Self, AttentionError> {
        if counted.is_yes() && category == AttentionCategory::ReviewFollowUp {
            return Err(AttentionError::CountedReviewFollowUp);
        }
        if counted.is_yes() && category == AttentionCategory::TeamRequest {
            return Err(AttentionError::CountedTeamRequest);
        }
        if counted.is_yes() && muted.is_yes() {
            return Err(AttentionError::CountedMutedRepository);
        }
        Ok(Self { category, counted })
    }

    pub fn category(&self) -> AttentionCategory {
        self.category
    }

    pub fn counted(&self) -> bool {
        self.counted.is_yes()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BadgeCount {
    count: u32,
}

impl BadgeCount {
    pub fn new(count: u32) -> Self {
        Self { count }
    }

    pub fn count(&self) -> u32 {
        self.count
    }
}

pub fn classify(
    pull_request: &PullRequestSnapshot,
    viewer: &Viewer,
    bots: &KnownBots,
    muted: &MutedRepositories,
    readiness: &MergeReadiness,
) -> Option<Attention> {
    let (category, counted) = if !unanswered_activity(pull_request, viewer, bots).is_empty() {
        (AttentionCategory::Respond, true)
    } else if viewer_is_author(pull_request, viewer) {
        if !standing_approvals(pull_request, bots).is_empty() {
            (
                AttentionCategory::Approved,
                !matches!(readiness, MergeReadiness::Waiting(_)),
            )
        } else {
            early_blockers(pull_request, readiness)?;
            (AttentionCategory::Respond, true)
        }
    } else if pull_request
        .review_requests()
        .contains(&ReviewRequestTarget::Me)
    {
        (AttentionCategory::Review, true)
    } else if !follow_up_replies(pull_request, viewer, bots).is_empty() {
        (AttentionCategory::ReviewFollowUp, false)
    } else if !pull_request.review_requests().is_empty() {
        (AttentionCategory::TeamRequest, false)
    } else {
        return None;
    };

    let is_muted = muted.contains(pull_request.reference());
    Attention::new(
        category,
        Counted::from(counted && !is_muted),
        Muted::from(is_muted),
    )
    .ok()
}

pub fn follow_up_replies<'a>(
    pull_request: &'a PullRequestSnapshot,
    viewer: &Viewer,
    bots: &KnownBots,
) -> Vec<&'a Comment> {
    if viewer_is_author(pull_request, viewer) {
        return Vec::new();
    }
    pull_request
        .unresolved_threads()
        .iter()
        .filter(|thread| thread.viewer_took_part())
        .map(|thread| thread.last_comment())
        .filter(|comment| {
            comment.author().login() != viewer.account().login()
                && bots.treats_as_human(comment.author())
                && Some(comment.time()) > pull_request.viewer_latest_review()
        })
        .collect()
}

pub fn viewer_is_author(pull_request: &PullRequestSnapshot, viewer: &Viewer) -> bool {
    pull_request.author().login() == viewer.account().login()
}

fn latest_opinions<'a>(
    pull_request: &'a PullRequestSnapshot,
    bots: &KnownBots,
) -> impl Iterator<Item = &'a ReviewOpinion> {
    let key = |opinion: &'a ReviewOpinion| {
        (
            opinion.time(),
            opinion.verdict() == ReviewVerdict::ChangesRequested,
            opinion.id(),
        )
    };
    let mut latest = BTreeMap::<&Login, &ReviewOpinion>::new();
    for opinion in pull_request.opinions() {
        let reviewer = opinion.reviewer();
        if bots.treats_as_human(reviewer) {
            let current = latest.entry(reviewer.login()).or_insert(opinion);
            if key(opinion) > key(current) {
                *current = opinion;
            }
        }
    }
    latest.into_values()
}

pub fn standing_approvals<'a>(
    pull_request: &'a PullRequestSnapshot,
    bots: &KnownBots,
) -> Vec<&'a ReviewOpinion> {
    latest_opinions(pull_request, bots)
        .filter(|opinion| opinion.verdict() == ReviewVerdict::Approved)
        .collect()
}

pub struct Unanswered<'a> {
    pub by: &'a Actor,
    pub change_request: Option<&'a ReviewOpinion>,
    pub comments: Vec<&'a Comment>,
}

impl<'a> Unanswered<'a> {
    fn new(by: &'a Actor) -> Self {
        Self {
            by,
            change_request: None,
            comments: Vec::new(),
        }
    }
}

pub fn latest_viewer_push(
    author: &Actor,
    commits: &[BranchCommit],
    viewer: &Viewer,
    updated_at: Timestamp,
) -> Option<Timestamp> {
    let me = viewer.account().login();
    if author.login() != me {
        return None;
    }
    commits
        .iter()
        .filter(|commit| {
            commit.author() == Some(me)
                && (commit.committer() == Some(me) || commit.via_web().is_yes())
                && !commit.merge().is_yes()
        })
        .map(BranchCommit::committed_at)
        .filter(|time| *time <= updated_at)
        .max()
}

/// A rebase by someone else drops the viewer's commits from the current list,
/// which must not withdraw an answer the viewer already gave.
pub fn retained_viewer_push(
    previous: Option<&PullRequestSnapshot>,
    current: Option<Timestamp>,
) -> Option<Timestamp> {
    // A saved snapshot may already contain a push from a clock that ran ahead.
    let saved = previous.and_then(|old| {
        old.latest_viewer_push()
            .filter(|time| *time <= old.updated_at())
    });
    saved.max(current)
}

/// Combines the latest qualifying commit with the push saved at the previous sync.
pub fn current_viewer_push(
    author: &Actor,
    commits: &[BranchCommit],
    viewer: &Viewer,
    updated_at: Timestamp,
    previous: Option<&PullRequestSnapshot>,
) -> Option<Timestamp> {
    retained_viewer_push(
        previous,
        latest_viewer_push(author, commits, viewer, updated_at),
    )
}

fn viewer_latest_top_level_comment(
    pull_request: &PullRequestSnapshot,
    viewer: &Viewer,
) -> Option<Timestamp> {
    let me = viewer.account().login();
    pull_request
        .top_level_comments()
        .iter()
        .filter(|comment| comment.author().login() == me)
        .map(Comment::time)
        .max()
}

/// Returns an empty list if the viewer did not write the pull request.
/// Entries are in login order. Each entry's comments are oldest first.
pub fn unanswered_activity<'a>(
    pull_request: &'a PullRequestSnapshot,
    viewer: &Viewer,
    bots: &KnownBots,
) -> Vec<Unanswered<'a>> {
    if !viewer_is_author(pull_request, viewer) {
        return Vec::new();
    }

    let push = pull_request.latest_viewer_push();
    let reply = viewer_latest_top_level_comment(pull_request, viewer);
    let mut entries = BTreeMap::new();
    for opinion in latest_opinions(pull_request, bots) {
        if opinion.verdict() == ReviewVerdict::ChangesRequested
            && Some(opinion.time()) > push
            && Some(opinion.time()) > reply
        {
            let by = opinion.reviewer();
            entries.insert(
                by.login(),
                Unanswered {
                    change_request: Some(opinion),
                    ..Unanswered::new(by)
                },
            );
        }
    }

    let me = viewer.account().login();
    let recent = pull_request
        .top_level_comments()
        .iter()
        .filter(|comment| Some(comment.time()) > reply);
    let comments = pull_request
        .unresolved_threads()
        .iter()
        .map(|thread| thread.last_comment())
        .chain(recent)
        .filter(|comment| {
            comment.author().login() != me
                && bots.treats_as_human(comment.author())
                && Some(comment.time()) > push
        });
    group_unanswered(entries, comments)
}

pub(crate) fn group_unanswered<'a>(
    mut entries: BTreeMap<&'a Login, Unanswered<'a>>,
    comments: impl IntoIterator<Item = &'a Comment>,
) -> Vec<Unanswered<'a>> {
    for comment in comments {
        let by = comment.author();
        entries
            .entry(by.login())
            .or_insert_with(|| Unanswered::new(by))
            .comments
            .push(comment);
    }
    for entry in entries.values_mut() {
        entry.comments.sort_by_key(|comment| comment.time());
    }
    entries.into_values().collect()
}

pub fn count<'a>(attentions: impl IntoIterator<Item = &'a Attention>) -> BadgeCount {
    let total = attentions
        .into_iter()
        .filter(|attention| attention.counted())
        .fold(0u32, |total, _| total.saturating_add(1));
    BadgeCount::new(total)
}
