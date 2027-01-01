use crate::account_file::{self, Invalid, Unreadable};
use async_trait::async_trait;
use pr_nudger_application::{errors::StoreError, ports::SnapshotStore};
use pr_nudger_domain::{
    error::ValueError,
    identity::{Account, Actor, ActorKind, Host, Login, PullRequestRef, RepositoryName, Viewer},
    merge_readiness::{Blocker, Blockers, MergeReadiness, WaitReason, WaitReasons},
    open_target::OpenTarget,
    pull_request::{
        CheckRollup, Comment, CommentId, ConflictState, DiscussionCounts, Excerpt, FailedCheck,
        FailedChecks, MergeInputs, MergeState, PullRequestError, PullRequestSnapshot,
        ReviewDecision, ReviewId, ReviewOpinion, ReviewRequestTarget, ReviewThread, ReviewVerdict,
        Snapshot,
    },
    time::Timestamp,
    tracking::TrackedPullRequests,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
};

const VERSION: u64 = 3;

pub struct FileSnapshotStore {
    dir: PathBuf,
}

impl FileSnapshotStore {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }
    fn path(&self, account: &Account) -> PathBuf {
        account_file::path(&self.dir, "snapshot", account)
    }
}

#[async_trait]
impl SnapshotStore for FileSnapshotStore {
    async fn save(&self, tracked: &TrackedPullRequests) -> Result<(), StoreError> {
        account_file::save(
            VERSION,
            self.path(tracked.account()),
            tracked.account(),
            Tracking::from(tracked),
        )
        .await
    }
    async fn load(&self, account: &Account) -> Result<Option<TrackedPullRequests>, StoreError> {
        account_file::load(
            VERSION,
            self.path(account),
            Some(account),
            Unreadable::Ignore,
            Tracking::restore,
        )
        .await
    }
    async fn delete(&self, account: &Account) -> Result<(), StoreError> {
        account_file::delete(self.path(account)).await
    }
}

#[derive(Serialize, Deserialize)]
struct Tracking {
    snapshot: Option<StoredSnapshot>,
    panel_closed_at: Option<i64>,
    readiness: Vec<(Reference, Readiness)>,
    event_times: Vec<(Reference, i64)>,
}

#[derive(Serialize, Deserialize)]
struct StoredSnapshot {
    fetched_at: i64,
    viewer_host: String,
    viewer_login: String,
    pull_requests: Vec<Request>,
}

impl From<&TrackedPullRequests> for Tracking {
    fn from(t: &TrackedPullRequests) -> Self {
        Self {
            snapshot: t.snapshot().map(|s| StoredSnapshot {
                fetched_at: s.fetched_at().millis(),
                viewer_host: s.viewer().account().host().as_str().into(),
                viewer_login: s.viewer().account().login().as_str().into(),
                pull_requests: s.pull_requests().values().map(Request::from).collect(),
            }),
            panel_closed_at: t.panel_closed_at().map(|t| t.millis()),
            readiness: t
                .readiness()
                .iter()
                .map(|(r, v)| (r.into(), v.into()))
                .collect(),
            event_times: t
                .event_times()
                .iter()
                .map(|(r, t)| (r.into(), t.millis()))
                .collect(),
        }
    }
}

impl Tracking {
    fn restore(account: Account, file: Self) -> Result<TrackedPullRequests, Invalid> {
        let mut tracked = TrackedPullRequests::new(account);
        if let Some(at) = file.panel_closed_at {
            tracked.record_panel_closed(Timestamp::new(at));
        }
        if let Some(s) = file.snapshot {
            let viewer = Viewer::new(Account::new(
                Host::new(&s.viewer_host)?,
                Login::new(&s.viewer_login)?,
            ));
            let snapshot = Snapshot::new(
                Timestamp::new(s.fetched_at),
                viewer,
                s.pull_requests
                    .into_iter()
                    .map(Request::restore)
                    .collect::<Result<_, _>>()?,
            )?;
            let readiness = restore_map(&snapshot, file.readiness, Readiness::restore)?;
            let times = restore_map(&snapshot, file.event_times, |t, _| Ok(Timestamp::new(t)))?;
            tracked.record_sync(snapshot, readiness, times)?;
        } else if !file.readiness.is_empty() || !file.event_times.is_empty() {
            return Err("tracking data without a snapshot".into());
        }
        Ok(tracked)
    }
}

// record_sync prunes stale keys during a live sync. On disk they indicate corruption.
fn restore_map<T, V>(
    snapshot: &Snapshot,
    entries: Vec<(Reference, T)>,
    convert: impl Fn(T, &Host) -> Result<V, ValueError>,
) -> Result<BTreeMap<PullRequestRef, V>, Invalid> {
    let mut map = BTreeMap::new();
    for (key, value) in entries {
        let key = key.restore()?;
        if !snapshot.pull_requests().contains_key(&key) {
            return Err("unknown pull request".into());
        }
        let value = convert(value, key.host())?;
        if map.insert(key, value).is_some() {
            return Err(PullRequestError::DuplicatePullRequest.into());
        }
    }
    Ok(map)
}

#[derive(Serialize, Deserialize)]
struct Reference {
    host: String,
    owner: String,
    repository: String,
    number: u32,
}

impl From<&PullRequestRef> for Reference {
    fn from(r: &PullRequestRef) -> Self {
        Self {
            host: r.host().as_str().into(),
            owner: r.repository().owner().into(),
            repository: r.repository().name().into(),
            number: r.number(),
        }
    }
}

impl Reference {
    fn restore(self) -> Result<PullRequestRef, ValueError> {
        PullRequestRef::new(
            Host::new(&self.host)?,
            RepositoryName::new(self.owner, self.repository)?,
            self.number,
        )
        .map_err(ValueError::from)
    }
}

pr_nudger_domain::mirror_enum! {
    #[derive(Serialize, Deserialize)]
    enum Kind mirrors ActorKind { Human, Bot }
}

pr_nudger_domain::mirror_enum! {
    #[derive(Serialize, Deserialize)]
    enum Verdict mirrors ReviewVerdict { Approved, ChangesRequested }
}

pr_nudger_domain::mirror_enum! {
    #[derive(Serialize, Deserialize)]
    enum ReviewTarget mirrors ReviewRequestTarget { Me, Team }
}

pr_nudger_domain::mirror_enum! {
    #[derive(Serialize, Deserialize)]
    enum Conflict mirrors ConflictState { Mergeable, Conflicting, Unknown }
}

pr_nudger_domain::mirror_enum! {
    #[derive(Serialize, Deserialize)]
    enum State mirrors MergeState {
        Clean, HasHooks, Unstable, Blocked, Behind, Dirty, Draft, Unknown,
    }
}

pr_nudger_domain::mirror_enum! {
    #[derive(Serialize, Deserialize)]
    enum Decision mirrors ReviewDecision { Approved, ChangesRequested, ReviewRequired }
}

pr_nudger_domain::mirror_enum! {
    #[derive(Serialize, Deserialize)]
    enum Reason mirrors WaitReason { MoreApprovalsNeeded, ChecksRunning, Draft, Computing, Unknown }
}

#[derive(Serialize, Deserialize)]
struct StoredActor {
    login: String,
    kind: Kind,
    avatar_url: String,
}

impl From<&Actor> for StoredActor {
    fn from(a: &Actor) -> Self {
        Self {
            login: a.login().as_str().into(),
            kind: (&a.kind()).into(),
            avatar_url: a.avatar_url().into(),
        }
    }
}

impl StoredActor {
    fn restore(self) -> Result<Actor, ValueError> {
        Ok(Actor::new(
            Login::new(&self.login)?,
            self.kind.into(),
            self.avatar_url,
        ))
    }
}

#[derive(Serialize, Deserialize)]
struct Opinion {
    id: String,
    reviewer: StoredActor,
    verdict: Verdict,
    time: i64,
    target: String,
}

impl From<&ReviewOpinion> for Opinion {
    fn from(o: &ReviewOpinion) -> Self {
        Self {
            id: o.id().value().into(),
            reviewer: o.reviewer().into(),
            verdict: (&o.verdict()).into(),
            time: o.time().millis(),
            target: o.target().as_str().into(),
        }
    }
}

impl Opinion {
    fn restore(self, host: &Host) -> Result<ReviewOpinion, ValueError> {
        Ok(ReviewOpinion::new(
            ReviewId::new(self.id),
            self.reviewer.restore()?,
            self.verdict.into(),
            Timestamp::new(self.time),
            OpenTarget::new(&self.target, host)?,
        ))
    }
}

#[derive(Serialize, Deserialize)]
struct StoredComment {
    id: String,
    author: StoredActor,
    time: i64,
    excerpt: String,
    target: String,
}

impl From<&Comment> for StoredComment {
    fn from(c: &Comment) -> Self {
        Self {
            id: c.id().value().into(),
            author: c.author().into(),
            time: c.time().millis(),
            excerpt: c.excerpt().as_str().into(),
            target: c.target().as_str().into(),
        }
    }
}

impl StoredComment {
    fn restore(self, host: &Host) -> Result<Comment, ValueError> {
        Ok(Comment::new(
            CommentId::new(self.id),
            self.author.restore()?,
            Timestamp::new(self.time),
            Excerpt::new(&self.excerpt),
            OpenTarget::new(&self.target, host)?,
        ))
    }
}

#[derive(Serialize, Deserialize)]
struct StoredThread {
    last_comment: StoredComment,
    viewer_took_part: bool,
}

#[derive(Serialize, Deserialize)]
struct StoredDiscussionCounts {
    comments: u32,
    unresolved_threads: u32,
}

#[derive(Serialize, Deserialize)]
struct Request {
    reference: Reference,
    title: String,
    target: String,
    author: StoredActor,
    draft: bool,
    updated_at: i64,
    conflict_state: Conflict,
    merge_state: State,
    review_decision: Option<Decision>,
    check_rollup: Rollup,
    review_requests: Vec<ReviewTarget>,
    opinions: Vec<Opinion>,
    #[serde(default)]
    discussion_counts: Option<StoredDiscussionCounts>,
    unresolved_threads: Vec<StoredThread>,
    viewer_latest_review: Option<i64>,
    top_level_comments: Vec<StoredComment>,
    latest_viewer_push: Option<i64>,
    seen_comments: Vec<String>,
    seen_reviews: Vec<String>,
}

impl From<&PullRequestSnapshot> for Request {
    fn from(p: &PullRequestSnapshot) -> Self {
        let inputs = p.merge_inputs();
        Self {
            reference: p.reference().into(),
            title: p.title().into(),
            target: p.target().as_str().into(),
            author: p.author().into(),
            draft: p.draft(),
            updated_at: p.updated_at().millis(),
            conflict_state: (&inputs.conflict_state()).into(),
            merge_state: (&inputs.merge_state()).into(),
            review_decision: inputs.review_decision().as_ref().map(Into::into),
            check_rollup: match inputs.check_rollup() {
                CheckRollup::None => Rollup::None,
                CheckRollup::Passing => Rollup::Passing,
                CheckRollup::Pending => Rollup::Pending,
                CheckRollup::Failing(checks) => Rollup::Failing(checks.into()),
            },
            review_requests: p.review_requests().iter().map(Into::into).collect(),
            opinions: p.opinions().iter().map(Into::into).collect(),
            discussion_counts: p.discussion_counts().map(|counts| StoredDiscussionCounts {
                comments: counts.comments(),
                unresolved_threads: counts.unresolved_threads(),
            }),
            unresolved_threads: p
                .unresolved_threads()
                .iter()
                .map(|thread| StoredThread {
                    last_comment: thread.last_comment().into(),
                    viewer_took_part: thread.viewer_took_part(),
                })
                .collect(),
            viewer_latest_review: p.viewer_latest_review().map(|t| t.millis()),
            top_level_comments: p.top_level_comments().iter().map(Into::into).collect(),
            latest_viewer_push: p.latest_viewer_push().map(|t| t.millis()),
            seen_comments: p
                .seen_comments()
                .iter()
                .map(|id| id.value().into())
                .collect(),
            seen_reviews: p
                .seen_reviews()
                .iter()
                .map(|id| id.value().into())
                .collect(),
        }
    }
}

fn seen_ids<T: Ord>(ids: Vec<String>, new: impl Fn(String) -> T) -> Result<BTreeSet<T>, Invalid> {
    let count = ids.len();
    let set: BTreeSet<_> = ids.into_iter().map(new).collect();
    if set.len() != count {
        return Err("duplicate seen ID".into());
    }
    Ok(set)
}

impl Request {
    fn restore(self) -> Result<PullRequestSnapshot, Invalid> {
        let reference = self.reference.restore()?;
        let host = reference.host();
        let target = OpenTarget::new(&self.target, host)?;
        let rollup = match self.check_rollup {
            Rollup::None => CheckRollup::None,
            Rollup::Passing => CheckRollup::Passing,
            Rollup::Pending => CheckRollup::Pending,
            Rollup::Failing(checks) => CheckRollup::Failing(checks.restore(host)?),
        };
        let inputs = MergeInputs::new(
            self.conflict_state.into(),
            self.merge_state.into(),
            self.review_decision.map(Into::into),
            rollup,
        );
        let opinions = self
            .opinions
            .into_iter()
            .map(|o| o.restore(host))
            .collect::<Result<_, _>>()?;
        let threads = self
            .unresolved_threads
            .into_iter()
            .map(|thread| {
                Ok(ReviewThread::new(
                    thread.last_comment.restore(host)?,
                    thread.viewer_took_part.into(),
                ))
            })
            .collect::<Result<Vec<_>, ValueError>>()?;
        let top_level = self
            .top_level_comments
            .into_iter()
            .map(|c| c.restore(host))
            .collect::<Result<Vec<_>, _>>()?;
        let request = PullRequestSnapshot::new(
            reference,
            self.title,
            target,
            self.author.restore()?,
            self.draft,
            Timestamp::new(self.updated_at),
            inputs,
        )
        .with_reviews(
            self.review_requests.into_iter().map(Into::into).collect(),
            opinions,
        )
        .with_comments(threads, top_level)
        .with_viewer_latest_review(self.viewer_latest_review.map(Timestamp::new))
        .with_latest_viewer_push(self.latest_viewer_push.map(Timestamp::new))
        .with_seen_ids(
            seen_ids(self.seen_comments, CommentId::new)?,
            seen_ids(self.seen_reviews, ReviewId::new)?,
        );
        Ok(match self.discussion_counts {
            Some(counts) => request.with_discussion_counts(DiscussionCounts::new(
                counts.comments,
                counts.unresolved_threads,
            )),
            None => request,
        })
    }
}

#[derive(Serialize, Deserialize)]
enum Rollup {
    None,
    Passing,
    Pending,
    Failing(Checks),
}

#[derive(Serialize, Deserialize)]
struct Checks(Vec<(String, String)>);

impl From<&FailedChecks> for Checks {
    fn from(checks: &FailedChecks) -> Self {
        Self(
            checks
                .items()
                .iter()
                .map(|c| (c.name().into(), c.target().as_str().into()))
                .collect(),
        )
    }
}

impl Checks {
    fn restore(self, host: &Host) -> Result<FailedChecks, ValueError> {
        let checks = self
            .0
            .into_iter()
            .map(|(name, url)| {
                let target = OpenTarget::new(&url, host)?;
                FailedCheck::new(name, target).map_err(ValueError::from)
            })
            .collect::<Result<_, ValueError>>()?;
        FailedChecks::new(checks).map_err(ValueError::from)
    }
}

#[derive(Serialize, Deserialize)]
enum Obstacle {
    Conflict,
    FailedChecks(Checks),
    BehindBase,
}

#[derive(Serialize, Deserialize)]
enum Readiness {
    Ready { non_required_check_failed: bool },
    Blocked(Vec<Obstacle>),
    Waiting(Vec<Reason>),
}

impl From<&MergeReadiness> for Readiness {
    fn from(r: &MergeReadiness) -> Self {
        match r {
            MergeReadiness::Ready {
                non_required_check_failed,
            } => Self::Ready {
                non_required_check_failed: *non_required_check_failed,
            },
            MergeReadiness::Blocked(b) => Self::Blocked(
                b.items()
                    .iter()
                    .map(|v| match v {
                        Blocker::Conflict => Obstacle::Conflict,
                        Blocker::BehindBase => Obstacle::BehindBase,
                        Blocker::FailedChecks(c) => Obstacle::FailedChecks(c.into()),
                    })
                    .collect(),
            ),
            MergeReadiness::Waiting(w) => Self::Waiting(w.items().iter().map(Into::into).collect()),
        }
    }
}

impl Readiness {
    fn restore(self, host: &Host) -> Result<MergeReadiness, ValueError> {
        Ok(match self {
            Self::Ready {
                non_required_check_failed,
            } => MergeReadiness::Ready {
                non_required_check_failed,
            },
            Self::Blocked(items) => MergeReadiness::Blocked(Blockers::new(
                items
                    .into_iter()
                    .map(|v| {
                        Ok(match v {
                            Obstacle::Conflict => Blocker::Conflict,
                            Obstacle::BehindBase => Blocker::BehindBase,
                            Obstacle::FailedChecks(c) => Blocker::FailedChecks(c.restore(host)?),
                        })
                    })
                    .collect::<Result<_, ValueError>>()?,
            )?),
            Self::Waiting(items) => MergeReadiness::Waiting(WaitReasons::new(
                items.into_iter().map(Into::into).collect(),
            )?),
        })
    }
}
