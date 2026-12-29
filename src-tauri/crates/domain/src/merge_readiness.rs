use crate::{error::ValueError, open_target::OpenTarget};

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
