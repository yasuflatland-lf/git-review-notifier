use super::{
    convert::{Result, actor, status, timestamp},
    detail::Detailed,
    response::{self, Request, Reviewer, Summary},
};
use pr_nudger_domain::{
    attention::current_viewer_push,
    identity::{Account, Actor, ActorKind, Host, Login, PullRequestRef, Viewer},
    open_target::OpenTarget,
    pull_request::{
        BranchCommit, CheckRollup, CommittedViaWeb, ConflictState, DiscussionCounts, FailedChecks,
        MergeCommit, MergeInputs, MergeState, PullRequestSnapshot, ReviewDecision, ReviewId,
        ReviewOpinion, ReviewRequestTarget as Target, ReviewVerdict, StatusState,
    },
    time::Timestamp,
};
use serde_json::Value;

fn branch_commit(commit: response::RecentCommit) -> Result<BranchCommit> {
    let login = |actor: Option<response::GitActor>| {
        actor
            .and_then(|actor| actor.user)
            .map(|user| Login::new(&user.login))
            .transpose()
    };
    Ok(BranchCommit::new(
        login(commit.author)?,
        login(commit.committer)?,
        CommittedViaWeb::from(commit.committed_via_web),
        MergeCommit::from(commit.parents.total_count >= 2),
        timestamp(&commit.committed_date)?,
    ))
}

pub(super) fn review_verdict(state: &str) -> Result<Option<ReviewVerdict>> {
    match state {
        "APPROVED" => Ok(Some(ReviewVerdict::Approved)),
        "CHANGES_REQUESTED" => Ok(Some(ReviewVerdict::ChangesRequested)),
        "DISMISSED" | "COMMENTED" | "PENDING" => Ok(None),
        _ => Err("unknown review state".into()),
    }
}

fn opinions(reviews: Vec<response::Review>, host: &Host) -> Result<Vec<ReviewOpinion>> {
    let mut items = Vec::new();
    for review in reviews {
        let Some(author) = review.author else {
            continue;
        };
        let Some(verdict) = review_verdict(&review.state)? else {
            continue;
        };
        let time = review.submitted_at.as_deref();
        items.push(ReviewOpinion::new(
            ReviewId::new(review.id),
            actor(author)?,
            verdict,
            timestamp(time.ok_or("missing review time")?)?,
            OpenTarget::new(&review.url, host)?,
        ));
    }
    Ok(items)
}

pub(super) fn conflict_state(value: &str) -> Result<ConflictState> {
    Ok(match value {
        "MERGEABLE" => ConflictState::Mergeable,
        "CONFLICTING" => ConflictState::Conflicting,
        "UNKNOWN" => ConflictState::Unknown,
        _ => return Err("unknown mergeable value".into()),
    })
}

pub(super) fn merge_state(value: &str) -> Result<MergeState> {
    Ok(match value {
        "CLEAN" => MergeState::Clean,
        "HAS_HOOKS" => MergeState::HasHooks,
        "UNSTABLE" => MergeState::Unstable,
        "BLOCKED" => MergeState::Blocked,
        "BEHIND" => MergeState::Behind,
        "DIRTY" => MergeState::Dirty,
        "DRAFT" => MergeState::Draft,
        "UNKNOWN" => MergeState::Unknown,
        _ => return Err("unknown merge state".into()),
    })
}

pub(super) fn review_decision(value: &str) -> Result<ReviewDecision> {
    Ok(match value {
        "APPROVED" => ReviewDecision::Approved,
        "CHANGES_REQUESTED" => ReviewDecision::ChangesRequested,
        "REVIEW_REQUIRED" => ReviewDecision::ReviewRequired,
        _ => return Err("unknown review decision".into()),
    })
}

pub(super) struct Listed {
    viewer: Viewer,
    pub(super) id: String,
    title: String,
    target: OpenTarget,
    author: Actor,
    draft: bool,
    commits: Vec<BranchCommit>,
    requests: Vec<Target>,
    reviews: Vec<ReviewOpinion>,
    conflict: ConflictState,
    state: MergeState,
    decision: Option<ReviewDecision>,
    updated: Timestamp,
    counts: DiscussionCounts,
    rollup: Option<StatusState>,
}

fn discussion_counts(pr: &Summary) -> DiscussionCounts {
    let threads = &pr.review_threads.nodes;
    let unresolved = threads.iter().filter(|t| !t.is_resolved).count();
    let total = pr.total_comments_count.unwrap_or_default();
    DiscussionCounts::new(total, unresolved as u32)
}

fn review_requests(requests: Vec<Request>, account: &Account) -> Vec<Target> {
    use Target::{Me, Team};
    requests
        .into_iter()
        .filter_map(|r| match r.requested_reviewer {
            None | Some(Reviewer::Team | Reviewer::EnterpriseTeam) => Some(Team),
            Some(Reviewer::User { login }) => (login == account.login().as_str()).then_some(Me),
            Some(Reviewer::Mannequin | Reviewer::Bot) => None,
            Some(Reviewer::Unknown) => {
                tracing::warn!("Skipping a GitHub reviewer of an unknown type");
                None
            }
        })
        .collect()
}

impl Listed {
    pub(super) fn rollup(&self) -> Option<StatusState> {
        self.rollup
    }

    pub(super) fn viewer(&self) -> &Viewer {
        &self.viewer
    }

    pub(super) fn new(node: Value, account: &Account) -> Result<Self> {
        let pr: Summary = serde_json::from_value(node).map_err(|error| {
            super::transport::warn_json("Summaries", &error);
            "malformed pull request fields"
        })?;
        if pr.kind != "PullRequest" || pr.id.is_empty() {
            return Err("invalid pull request node".into());
        }
        let updated = timestamp(&pr.updated_at)?;
        let counts = discussion_counts(&pr);
        let head = pr.commits.nodes.last();
        let checks = head.and_then(|h| h.commit.status_check_rollup.as_ref());
        let rollup = checks.map(|r| status(&r.state)).transpose()?;
        let host = account.host();
        let author = match pr.author {
            Some(a) => actor(a)?,
            None => Actor::new(Login::new("ghost")?, ActorKind::Human, String::new()),
        };
        let recent = pr.recent_commits.nodes.into_iter();
        let commits = recent.map(|node| branch_commit(node.commit));
        let decision = pr.review_decision.as_deref();
        Ok(Self {
            viewer: Viewer::new(account.clone()),
            id: pr.id,
            title: pr.title,
            draft: pr.is_draft,
            author,
            commits: commits.collect::<Result<_>>()?,
            requests: review_requests(pr.review_requests.nodes, account),
            reviews: opinions(pr.latest_opinionated_reviews.nodes, host)?,
            conflict: conflict_state(&pr.mergeable)?,
            state: merge_state(&pr.merge_state_status)?,
            decision: decision.map(review_decision).transpose()?,
            target: OpenTarget::new(&pr.url, host)?,
            updated,
            counts,
            rollup,
        })
    }

    pub(super) fn failing(&self) -> bool {
        self.rollup.is_some_and(StatusState::is_failing)
    }

    pub(super) fn needs_detail(&self, previous: Option<&PullRequestSnapshot>) -> bool {
        previous.is_none_or(|old| {
            old.updated_at() != self.updated
                || old.discussion_counts() != Some(self.counts)
                || (self.failing()
                    && !matches!(old.merge_inputs().check_rollup(), CheckRollup::Failing(_)))
        })
    }

    pub(super) fn snapshot(
        self,
        reference: PullRequestRef,
        previous: Option<&PullRequestSnapshot>,
        detail: Option<Detailed>,
    ) -> Result<PullRequestSnapshot> {
        let detail = if let Some(detail) = detail {
            detail
        } else {
            let old = previous.ok_or("missing previous detail")?;
            Detailed {
                threads: old.unresolved_threads().to_vec(),
                top_level_comments: old.top_level_comments().to_vec(),
                viewer_latest_review: old.viewer_latest_review(),
                thread_ids: Vec::new(),
                checks: None,
            }
        };
        let rollup = match self.rollup {
            None => CheckRollup::None,
            Some(state) if state.is_pending() => CheckRollup::Pending,
            Some(state) if state.is_failing() => match detail.checks {
                Some(items) => {
                    CheckRollup::Failing(FailedChecks::from_fetched(items, &self.target)?)
                }
                None => {
                    let old = previous.ok_or("missing previous checks")?;
                    old.merge_inputs().check_rollup().clone()
                }
            },
            Some(_) => CheckRollup::Passing,
        };
        let author = self.author;
        let updated = self.updated;
        let push = current_viewer_push(&author, &self.commits, &self.viewer, updated, previous);
        let inputs = MergeInputs::new(self.conflict, self.state, self.decision, rollup);
        let (title, target) = (self.title, self.target);
        Ok(PullRequestSnapshot::new(
            reference, title, target, author, self.draft, updated, inputs,
        )
        .with_discussion_counts(self.counts)
        .with_reviews(self.requests, self.reviews)
        .with_comments(detail.threads, detail.top_level_comments)
        .with_viewer_latest_review(detail.viewer_latest_review)
        .with_latest_viewer_push(push)
        .with_seen_since(previous, detail.thread_ids))
    }
}
