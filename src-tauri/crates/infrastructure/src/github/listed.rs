use super::{
    convert::{Result, actor, timestamp},
    detail::{comment, fetched_checks, review_summary, review_thread},
    response::{self, Reviewer, Summary},
};
use grn_domain::{
    attention,
    identity::{Account, Actor, ActorKind, Host, Login, PullRequestRef, Viewer},
    open_target::OpenTarget,
    pull_request::{
        BranchCommit, CheckRollup, Comment, CommittedViaWeb, ConflictState, DiscussionCounts,
        FailedChecks, MergeCommit, MergeInputs, MergeState, PullRequestSnapshot, ReviewDecision,
        ReviewId, ReviewOpinion, ReviewRequestTarget, ReviewVerdict, StatusState,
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
        items.push(ReviewOpinion::new(
            ReviewId::new(review.id),
            actor(author)?,
            verdict,
            timestamp(
                review
                    .submitted_at
                    .as_deref()
                    .ok_or("missing review time")?,
            )?,
            OpenTarget::new(&review.url, host)?,
        ));
    }
    Ok(items)
}

pub(super) fn status(value: &str) -> Result<StatusState> {
    Ok(match value {
        "ERROR" => StatusState::Error,
        "EXPECTED" => StatusState::Expected,
        "FAILURE" => StatusState::Failure,
        "PENDING" => StatusState::Pending,
        "SUCCESS" => StatusState::Success,
        _ => return Err("unknown status state".into()),
    })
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
    requests: Vec<ReviewRequestTarget>,
    reviews: Vec<ReviewOpinion>,
    conflict: ConflictState,
    state: MergeState,
    decision: Option<ReviewDecision>,
    updated: Timestamp,
    counts: DiscussionCounts,
    rollup: Option<StatusState>,
}

impl Listed {
    pub(super) fn new(node: Value, account: &Account) -> Result<Self> {
        let pr: Summary = serde_json::from_value(node).map_err(|error| {
            super::transport::warn_json("Summaries", &error);
            "malformed pull request fields"
        })?;
        if pr.kind != "PullRequest" || pr.id.is_empty() {
            return Err("invalid pull request node".into());
        }
        let updated = timestamp(&pr.updated_at)?;
        let unresolved = pr
            .review_threads
            .nodes
            .iter()
            .filter(|thread| !thread.is_resolved)
            .count();
        let counts = DiscussionCounts::new(
            pr.total_comments_count.unwrap_or_default(),
            unresolved as u32,
        );
        let head = pr.commits.nodes.last();
        let rollup = head
            .and_then(|head| head.commit.status_check_rollup.as_ref())
            .map(|r| status(&r.state))
            .transpose()?;
        let host = account.host();
        let author = match pr.author {
            Some(a) => actor(a)?,
            None => Actor::new(Login::new("ghost")?, ActorKind::Human, String::new()),
        };
        let viewer = Viewer::new(account.clone());
        let commits = pr
            .recent_commits
            .nodes
            .into_iter()
            .map(|node| branch_commit(node.commit))
            .collect::<Result<Vec<_>>>()?;
        let requests = pr
            .review_requests
            .nodes
            .into_iter()
            .filter_map(|r| match r.requested_reviewer {
                None | Some(Reviewer::Team | Reviewer::EnterpriseTeam) => {
                    Some(ReviewRequestTarget::Team)
                }
                Some(Reviewer::User { login }) => {
                    (login == account.login().as_str()).then_some(ReviewRequestTarget::Me)
                }
                Some(Reviewer::Mannequin | Reviewer::Bot) => None,
                Some(Reviewer::Unknown) => {
                    tracing::warn!("Skipping a GitHub reviewer of an unknown type");
                    None
                }
            })
            .collect();
        let reviews = opinions(pr.latest_opinionated_reviews.nodes, host)?;
        let conflict = conflict_state(&pr.mergeable)?;
        let state = merge_state(&pr.merge_state_status)?;
        let decision = pr
            .review_decision
            .as_deref()
            .map(review_decision)
            .transpose()?;
        Ok(Self {
            viewer,
            id: pr.id,
            title: pr.title,
            target: OpenTarget::new(&pr.url, host)?,
            draft: pr.is_draft,
            author,
            commits,
            requests,
            reviews,
            conflict,
            state,
            decision,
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
        detail: Option<response::PullRequest>,
    ) -> Result<PullRequestSnapshot> {
        let host = reference.host();
        let mut thread_ids = Vec::new();
        let (threads, top, latest_review, contexts) = if let Some(detail) = detail {
            let mut threads = Vec::new();
            for thread in detail.review_threads.nodes {
                if let Some((id, unresolved)) = review_thread(thread, &self.viewer, host)? {
                    thread_ids.push(id);
                    threads.extend(unresolved);
                }
            }
            let mut top = detail
                .comments
                .nodes
                .into_iter()
                .filter_map(|c| comment(c, host).transpose())
                .collect::<Result<Vec<_>>>()?;
            for review in detail.summary_reviews.nodes {
                if let Some(summary) = review_summary(review, host)? {
                    top.push(summary);
                }
            }
            top.sort_by_key(Comment::time);
            let latest_review = detail
                .viewer_latest_review
                .filter(|review| review.state != "PENDING")
                .and_then(|review| review.submitted_at)
                .as_deref()
                .map(timestamp)
                .transpose()?;
            let contexts = detail
                .commits
                .nodes
                .into_iter()
                .last()
                .and_then(|h| h.commit.status_check_rollup)
                .map(|r| r.contexts.nodes);
            (
                threads,
                top,
                latest_review,
                Some(contexts.unwrap_or_default()),
            )
        } else {
            let old = previous.ok_or("missing previous detail")?;
            (
                old.unresolved_threads().to_vec(),
                old.top_level_comments().to_vec(),
                old.viewer_latest_review(),
                None,
            )
        };
        let rollup = match self.rollup {
            None => CheckRollup::None,
            Some(state) if state.is_pending() => CheckRollup::Pending,
            Some(state) if state.is_failing() => match contexts {
                Some(items) => CheckRollup::Failing(FailedChecks::from_fetched(
                    fetched_checks(items, host)?,
                    &self.target,
                )?),
                None => previous
                    .ok_or("missing previous checks")?
                    .merge_inputs()
                    .check_rollup()
                    .clone(),
            },
            Some(_) => CheckRollup::Passing,
        };
        let push = attention::current_viewer_push(
            &self.author,
            &self.commits,
            &self.viewer,
            self.updated,
            previous,
        );
        Ok(PullRequestSnapshot::new(
            reference,
            self.title,
            self.target,
            self.author,
            self.draft,
            self.updated,
            MergeInputs::new(self.conflict, self.state, self.decision, rollup),
        )
        .with_discussion_counts(self.counts)
        .with_reviews(self.requests, self.reviews)
        .with_comments(threads, top)
        .with_viewer_latest_review(latest_review)
        .with_latest_viewer_push(push)
        .with_seen_since(previous, thread_ids))
    }
}
