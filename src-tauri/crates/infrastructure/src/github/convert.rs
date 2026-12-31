use super::response::{self, Context, Reviewer, Summary};
use grn_domain::{
    attention,
    departure::{Departure, DepartureOutcome},
    identity::{Account, Actor, ActorKind, Host, Login, PullRequestRef, RepositoryName, Viewer},
    open_target::OpenTarget,
    pull_request::{
        BranchCommit, CheckResult, CheckRollup, CheckRunConclusion, Comment, CommentId,
        CommentState, CommittedViaWeb, ConflictState, DiscussionCounts, FailedChecks, FetchedCheck,
        MergeCommit, MergeInputs, MergeState, PullRequestSnapshot, ReviewDecision, ReviewId,
        ReviewOpinion, ReviewRequestTarget, ReviewThread, ReviewVerdict, StatusState,
        ThreadComment, ThreadStart,
    },
    time::Timestamp,
};
use serde_json::Value;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

// Only static diagnostics and domain validation errors may reach the log.
type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

pub fn reference(node: &Value, host: &Host) -> Result<PullRequestRef> {
    let repo = &node["repository"];
    let name = RepositoryName::new(
        repo["owner"]["login"]
            .as_str()
            .ok_or("missing owner")?
            .into(),
        repo["name"].as_str().ok_or("missing repository")?.into(),
    )?;
    let number = node["number"]
        .as_u64()
        .and_then(|n| n.try_into().ok())
        .ok_or("invalid pull request number")?;
    Ok(PullRequestRef::new(host.clone(), name, number)?)
}

pub(super) fn timestamp(value: &str) -> Result<Timestamp> {
    let date = OffsetDateTime::parse(value, &Rfc3339).map_err(|_| "invalid timestamp")?;
    Ok(Timestamp::new(
        date.unix_timestamp_nanos().div_euclid(1_000_000) as i64,
    ))
}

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

fn actor(author: response::Author) -> Result<Actor> {
    build_actor(&author.kind, &author.login, author.avatar_url)
}

fn build_actor(kind: &str, login: &str, avatar: String) -> Result<Actor> {
    let kind = if kind == "Bot" {
        ActorKind::Bot
    } else {
        ActorKind::Human
    };
    Ok(Actor::new(Login::new(login)?, kind, avatar))
}

pub(super) fn departure(
    reference: &PullRequestRef,
    node: &Value,
) -> Result<Option<(Timestamp, Departure)>> {
    let (outcome, by) = match node["state"].as_str() {
        Some("OPEN") => return Ok(None),
        Some("MERGED") => (
            DepartureOutcome::Merged,
            node.get("mergedBy").ok_or("missing merger")?,
        ),
        Some("CLOSED") => {
            let events = node["timelineItems"]["nodes"]
                .as_array()
                .ok_or("invalid close events")?;
            let by = match events.last() {
                None => &Value::Null,
                Some(event) => event.get("actor").ok_or("missing closer")?,
            };
            (DepartureOutcome::Closed, by)
        }
        _ => return Err("unknown pull request state".into()),
    };
    let closed_at = timestamp(node["closedAt"].as_str().ok_or("missing close time")?)?;
    let actor = if by.is_null() {
        None
    } else {
        Some(build_actor(
            by["__typename"].as_str().ok_or("missing actor type")?,
            by["login"].as_str().ok_or("missing actor login")?,
            String::new(),
        )?)
    };
    Ok(Some((
        closed_at,
        Departure::new(reference.clone(), outcome, actor),
    )))
}

fn opinions(reviews: Vec<response::Review>, host: &Host) -> Result<Vec<ReviewOpinion>> {
    let mut items = Vec::new();
    for review in reviews {
        let Some(author) = review.author else {
            continue;
        };
        let verdict = match review.state.as_str() {
            "APPROVED" => ReviewVerdict::Approved,
            "CHANGES_REQUESTED" => ReviewVerdict::ChangesRequested,
            "DISMISSED" | "COMMENTED" | "PENDING" => continue,
            _ => return Err("unknown review state".into()),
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

/// The panel shows a single line. Keep up to 200 Unicode characters after collapsing whitespace.
const EXCERPT_CHARS: usize = 200;

fn excerpt(text: &str) -> String {
    text.split_whitespace()
        .flat_map(|word| word.chars().chain([' ']))
        .take(EXCERPT_CHARS)
        .collect::<String>()
        .trim_end()
        .into()
}

fn comment(item: response::Comment, host: &Host) -> Result<Option<Comment>> {
    let Some(author) = item.author else {
        return Ok(None);
    };
    Ok(Some(Comment::new(
        CommentId::new(item.id),
        actor(author)?,
        timestamp(item.published_at.as_deref().unwrap_or(&item.created_at))?,
        excerpt(&item.body_text),
        OpenTarget::new(&item.url, host)?,
    )))
}

fn review_summary(item: response::ReviewSummary, host: &Host) -> Result<Option<Comment>> {
    let (Some(author), Some(submitted_at)) = (item.author, item.submitted_at) else {
        return Ok(None);
    };
    if item.body_text.trim().is_empty() {
        return Ok(None);
    }
    Ok(Some(Comment::new(
        CommentId::new(item.id),
        actor(author)?,
        timestamp(&submitted_at)?,
        excerpt(&item.body_text),
        OpenTarget::new(&item.url, host)?,
    )))
}

fn comment_state(state: Option<&str>) -> CommentState {
    match state {
        Some("PENDING") => CommentState::Pending,
        _ => CommentState::Submitted,
    }
}

fn review_thread(
    thread: response::Thread,
    viewer: &Viewer,
    host: &Host,
) -> Result<Option<(CommentId, Option<ReviewThread>)>> {
    let mut raw = thread.comments.nodes;
    let comments: Vec<_> = raw
        .iter()
        .map(|c| {
            let start = c.reply_to.as_ref().map(|first| {
                ThreadStart::new(
                    first
                        .author
                        .as_ref()
                        .and_then(|a| Login::new(&a.login).ok()),
                    comment_state(Some(&first.state)),
                )
            });
            ThreadComment::new(
                CommentId::new(c.id.clone()),
                c.author.as_ref().and_then(|a| Login::new(&a.login).ok()),
                comment_state(c.state.as_deref()),
                start,
            )
        })
        .collect();
    let Some(selection) = ReviewThread::select(&comments, viewer) else {
        return Ok(None);
    };
    let id = comments[selection.last()].id().clone();
    let unresolved = if thread.is_resolved {
        None
    } else {
        comment(raw.swap_remove(selection.last()), host)?
            .map(|last| ReviewThread::new(last, selection.viewer_took_part()))
    };
    Ok(Some((id, unresolved)))
}

fn status(value: &str) -> Result<StatusState> {
    Ok(match value {
        "ERROR" => StatusState::Error,
        "EXPECTED" => StatusState::Expected,
        "FAILURE" => StatusState::Failure,
        "PENDING" => StatusState::Pending,
        "SUCCESS" => StatusState::Success,
        _ => return Err("unknown status state".into()),
    })
}

fn check_run_conclusion(value: Option<&str>) -> Result<Option<CheckRunConclusion>> {
    let Some(value) = value else {
        return Ok(None);
    };
    Ok(Some(match value {
        "ACTION_REQUIRED" => CheckRunConclusion::ActionRequired,
        "CANCELLED" => CheckRunConclusion::Cancelled,
        "FAILURE" => CheckRunConclusion::Failure,
        "NEUTRAL" => CheckRunConclusion::Neutral,
        "SKIPPED" => CheckRunConclusion::Skipped,
        "STALE" => CheckRunConclusion::Stale,
        "STARTUP_FAILURE" => CheckRunConclusion::StartupFailure,
        "SUCCESS" => CheckRunConclusion::Success,
        "TIMED_OUT" => CheckRunConclusion::TimedOut,
        _ => return Err("unknown check conclusion".into()),
    }))
}

fn conflict_state(value: &str) -> Result<ConflictState> {
    Ok(match value {
        "MERGEABLE" => ConflictState::Mergeable,
        "CONFLICTING" => ConflictState::Conflicting,
        "UNKNOWN" => ConflictState::Unknown,
        _ => return Err("unknown mergeable value".into()),
    })
}

fn merge_state(value: &str) -> Result<MergeState> {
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

fn review_decision(value: &str) -> Result<ReviewDecision> {
    Ok(match value {
        "APPROVED" => ReviewDecision::Approved,
        "CHANGES_REQUESTED" => ReviewDecision::ChangesRequested,
        "REVIEW_REQUIRED" => ReviewDecision::ReviewRequired,
        _ => return Err("unknown review decision".into()),
    })
}

fn fetched_checks(contexts: Vec<Context>, host: &Host) -> Result<Vec<FetchedCheck>> {
    let mut checks = Vec::new();
    for context in contexts {
        let (name, result, url) = match context {
            Context::CheckRun {
                name,
                conclusion,
                details_url,
            } => (
                name,
                CheckResult::Run(check_run_conclusion(conclusion.as_deref())?),
                details_url,
            ),
            Context::StatusContext {
                context,
                state,
                target_url,
            } => (context, CheckResult::Status(status(&state)?), target_url),
            Context::Unknown => {
                tracing::warn!("Skipping a GitHub check of an unknown type");
                continue;
            }
        };
        let target = url.and_then(|url| OpenTarget::new(&url, host).ok());
        checks.push(FetchedCheck::new(name, result, target));
    }
    Ok(checks)
}

pub struct Listed {
    viewer: Viewer,
    pub id: String,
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
    pub fn new(node: Value, account: &Account) -> Result<Self> {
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

    pub fn failing(&self) -> bool {
        self.rollup.is_some_and(StatusState::is_failing)
    }

    pub fn needs_detail(&self, previous: Option<&PullRequestSnapshot>) -> bool {
        previous.is_none_or(|old| {
            old.updated_at() != self.updated
                || old.discussion_counts() != Some(self.counts)
                || (self.failing()
                    && !matches!(old.merge_inputs().check_rollup(), CheckRollup::Failing(_)))
        })
    }

    pub fn snapshot(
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
