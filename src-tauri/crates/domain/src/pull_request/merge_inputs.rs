use super::checks::CheckRollup;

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
