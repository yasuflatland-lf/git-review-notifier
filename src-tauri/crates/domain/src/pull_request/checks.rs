use super::PullRequestError;
use crate::open_target::OpenTarget;

/// GitHub's `StatusState`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusState {
    Error,
    Expected,
    Failure,
    Pending,
    Success,
}

impl StatusState {
    pub fn is_failing(self) -> bool {
        matches!(self, Self::Error | Self::Failure)
    }

    pub fn is_pending(self) -> bool {
        matches!(self, Self::Expected | Self::Pending)
    }
}

/// GitHub's `CheckConclusionState` values the app knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckRunConclusion {
    ActionRequired,
    Cancelled,
    Failure,
    Neutral,
    Skipped,
    Stale,
    StartupFailure,
    Success,
    TimedOut,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckResult {
    /// A check run. `None` while it has no conclusion.
    Run(Option<CheckRunConclusion>),
    Status(StatusState),
}

impl CheckResult {
    /// `ActionRequired`, `Cancelled`, `Failure`, `Stale`, `StartupFailure` and `TimedOut` runs,
    /// and statuses for which `is_failing` holds.
    pub fn is_failure(self) -> bool {
        use CheckRunConclusion::*;
        match self {
            Self::Run(Some(
                ActionRequired | Cancelled | Failure | Stale | StartupFailure | TimedOut,
            )) => true,
            Self::Run(None | Some(Neutral | Skipped | Success)) => false,
            Self::Status(state) => state.is_failing(),
        }
    }
}

/// One check as fetched, before the failed ones are picked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FetchedCheck {
    name: String,
    result: CheckResult,
    target: Option<OpenTarget>,
}

impl FetchedCheck {
    pub fn new(name: String, result: CheckResult, target: Option<OpenTarget>) -> Self {
        Self {
            name,
            result,
            target,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FailedCheck {
    name: String,
    target: OpenTarget,
}

impl FailedCheck {
    pub fn new(name: String, target: OpenTarget) -> Result<Self, PullRequestError> {
        if name.is_empty() {
            return Err(PullRequestError::EmptyCheckName);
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
pub struct FailedChecks {
    items: Vec<FailedCheck>,
}

const LISTED_CHECK_LIMIT: usize = 3;

impl FailedChecks {
    /// Keeps failures in order. A check without its own target opens the checks tab.
    /// Returns `EmptyFailedChecks` if none failed, `EmptyCheckName` for a nameless failure,
    /// or the error from `checks_tab`.
    pub fn from_fetched(
        checks: Vec<FetchedCheck>,
        pull_request: &OpenTarget,
    ) -> Result<Self, PullRequestError> {
        let mut failed = Vec::new();
        for check in checks {
            if check.result.is_failure() {
                let target = match check.target {
                    Some(target) => target,
                    None => pull_request.checks_tab()?,
                };
                failed.push(FailedCheck::new(check.name, target)?);
            }
        }
        Self::new(failed)
    }

    pub fn new(items: Vec<FailedCheck>) -> Result<Self, PullRequestError> {
        if items.is_empty() {
            return Err(PullRequestError::EmptyFailedChecks);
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckRollup {
    None,
    Passing,
    Pending,
    Failing(FailedChecks),
}
