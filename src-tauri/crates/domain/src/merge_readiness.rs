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
    blockers.sort_by_key(Blocker::rank);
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

impl Blocker {
    /// Place in the "Blockers" table: conflict 0, failed checks 1, behind base 2.
    pub fn rank(&self) -> u8 {
        match self {
            Self::Conflict => 0,
            Self::FailedChecks(_) => 1,
            Self::BehindBase => 2,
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

const LISTED_CHECK_LIMIT: usize = 3;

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
