use crate::{
    open_target::OpenTarget,
    pull_request::{
        CheckRollup, ConflictState, FailedChecks, MergeState, PullRequestSnapshot, ReviewDecision,
    },
};

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum MergeReadinessError {
    #[error("blocked requires a blocker")]
    EmptyBlockers,
    #[error("waiting requires a reason")]
    EmptyWaitReasons,
}

/// Blockers the author can act on before anyone approves.
pub fn early_blockers(
    pull_request: &PullRequestSnapshot,
    readiness: &MergeReadiness,
) -> Option<Blockers> {
    if pull_request.draft() {
        return None;
    }
    let mut blockers = Vec::new();
    if let MergeReadiness::Blocked(current) = readiness
        && current.items().contains(&Blocker::Conflict)
    {
        blockers.push(Blocker::Conflict);
    }
    if let CheckRollup::Failing(checks) = pull_request.merge_inputs().check_rollup() {
        blockers.push(Blocker::FailedChecks(checks.clone()));
    }
    Blockers::new(blockers).ok()
}

pub fn evaluate(
    pull_request: &PullRequestSnapshot,
    previous: Option<&MergeReadiness>,
) -> MergeReadiness {
    let inputs = pull_request.merge_inputs();
    let conflict = inputs.conflict_state();
    let state = inputs.merge_state();
    if conflict == ConflictState::Unknown || state == MergeState::Unknown {
        return previous.cloned().unwrap_or_else(|| {
            MergeReadiness::Waiting(WaitReasons::single(WaitReason::Computing))
        });
    }

    let mut blockers = Vec::new();
    if conflict == ConflictState::Conflicting || state == MergeState::Dirty {
        blockers.push(Blocker::Conflict);
    }
    if let (MergeState::Blocked, CheckRollup::Failing(checks)) = (state, inputs.check_rollup()) {
        blockers.push(Blocker::FailedChecks(checks.clone()));
    }
    if state == MergeState::Behind {
        blockers.push(Blocker::BehindBase);
    }
    if let Ok(blockers) = Blockers::new(blockers) {
        return MergeReadiness::Blocked(blockers);
    }

    let mut reasons = Vec::new();
    if inputs.review_decision() == Some(ReviewDecision::ReviewRequired) {
        reasons.push(WaitReason::MoreApprovalsNeeded);
    }
    if matches!(inputs.check_rollup(), CheckRollup::Pending) {
        reasons.push(WaitReason::ChecksRunning);
    }
    if pull_request.draft() || state == MergeState::Draft {
        reasons.push(WaitReason::Draft);
    }
    if reasons.is_empty() && state == MergeState::Blocked {
        reasons.push(WaitReason::Unknown);
    }
    if let Ok(reasons) = WaitReasons::new(reasons) {
        return MergeReadiness::Waiting(reasons);
    }

    MergeReadiness::Ready {
        non_required_check_failed: state == MergeState::Unstable,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MergeReadiness {
    Ready { non_required_check_failed: bool },
    Blocked(Blockers),
    Waiting(WaitReasons),
}

impl MergeReadiness {
    /// What a status line opens: the failed-checks blocker's target when there is one, the pull request otherwise.
    pub fn open_target<'a>(&'a self, pull_request: &'a PullRequestSnapshot) -> &'a OpenTarget {
        if let Self::Blocked(blockers) = self {
            for blocker in blockers.items() {
                if matches!(blocker, Blocker::FailedChecks(_)) {
                    return blocker.open_target(pull_request);
                }
            }
        }
        pull_request.target()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Blocker {
    Conflict,
    FailedChecks(FailedChecks),
    BehindBase,
}

/// A blocker's kind, in the order of the "Blockers" table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum BlockerKind {
    Conflict,
    FailedChecks,
    BehindBase,
}

impl Blocker {
    pub fn kind(&self) -> BlockerKind {
        match self {
            Self::Conflict => BlockerKind::Conflict,
            Self::FailedChecks(_) => BlockerKind::FailedChecks,
            Self::BehindBase => BlockerKind::BehindBase,
        }
    }

    /// The first failed check for failed checks, the pull request otherwise.
    pub fn open_target<'a>(&'a self, pull_request: &'a PullRequestSnapshot) -> &'a OpenTarget {
        match self {
            Self::FailedChecks(checks) => checks.first().target(),
            Self::Conflict | Self::BehindBase => pull_request.target(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WaitReason {
    MoreApprovalsNeeded,
    ChecksRunning,
    Draft,
    Computing,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Blockers {
    items: Vec<Blocker>,
}

impl Blockers {
    pub fn new(mut items: Vec<Blocker>) -> Result<Self, MergeReadinessError> {
        if items.is_empty() {
            return Err(MergeReadinessError::EmptyBlockers);
        }
        items.sort_by_key(|blocker| blocker.kind());
        Ok(Self { items })
    }

    pub fn items(&self) -> &[Blocker] {
        &self.items
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaitReasons {
    items: Vec<WaitReason>,
}

impl WaitReasons {
    /// One reason. Cannot fail.
    pub fn single(reason: WaitReason) -> Self {
        Self {
            items: vec![reason],
        }
    }

    pub fn new(items: Vec<WaitReason>) -> Result<Self, MergeReadinessError> {
        if items.is_empty() {
            return Err(MergeReadinessError::EmptyWaitReasons);
        }
        Ok(Self { items })
    }

    pub fn items(&self) -> &[WaitReason] {
        &self.items
    }
}
