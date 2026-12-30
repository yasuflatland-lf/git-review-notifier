use crate::{
    error::ValueError,
    open_target::OpenTarget,
    pull_request::{
        CheckRollup, ConflictState, MergeInputs, MergeState, PullRequestSnapshot, ReviewDecision,
    },
};

pub fn evaluate(
    inputs: &MergeInputs,
    is_draft: bool,
    previous: Option<&MergeReadiness>,
) -> MergeReadiness {
    let conflict = inputs.conflict_state();
    let state = inputs.merge_state();
    if conflict == ConflictState::Unknown || state == MergeState::Unknown {
        return previous.cloned().unwrap_or_else(|| {
            MergeReadiness::Waiting(WaitReasons {
                items: vec![WaitReason::Computing],
            })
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
    if is_draft || state == MergeState::Draft {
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Blocker {
    Conflict,
    FailedChecks(FailedChecks),
    BehindBase,
}

impl Blocker {
    pub fn open_target(&self, pull_request: &PullRequestSnapshot) -> OpenTarget {
        match self {
            Self::FailedChecks(checks) => checks.items()[0].target().clone(),
            Self::Conflict | Self::BehindBase => pull_request.target().clone(),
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
pub struct Blockers {
    items: Vec<Blocker>,
}

impl Blockers {
    pub fn new(items: Vec<Blocker>) -> Result<Self, ValueError> {
        if items.is_empty() {
            return Err(ValueError::EmptyBlockers);
        }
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
    pub fn new(items: Vec<WaitReason>) -> Result<Self, ValueError> {
        if items.is_empty() {
            return Err(ValueError::EmptyWaitReasons);
        }
        Ok(Self { items })
    }

    pub fn items(&self) -> &[WaitReason] {
        &self.items
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FailedChecks {
    items: Vec<FailedCheck>,
}

impl FailedChecks {
    pub fn new(items: Vec<FailedCheck>) -> Result<Self, ValueError> {
        if items.is_empty() {
            return Err(ValueError::EmptyFailedChecks);
        }
        Ok(Self { items })
    }

    pub fn items(&self) -> &[FailedCheck] {
        &self.items
    }
}
