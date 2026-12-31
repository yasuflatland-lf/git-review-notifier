mod checks;
mod comment;
mod commit;
mod merge_inputs;
mod review;
mod snapshot;

pub use checks::{
    CheckResult, CheckRollup, CheckRunConclusion, FailedCheck, FailedChecks, FetchedCheck,
    StatusState,
};
pub use comment::{
    Comment, CommentId, CommentState, DiscussionCounts, Excerpt, ReviewThread, ThreadComment,
    ThreadSelection, ThreadStart, ViewerTookPart,
};
pub use commit::{BranchCommit, CommittedViaWeb, MergeCommit};
pub use merge_inputs::{ConflictState, MergeInputs, MergeState, ReviewDecision};
pub use review::{ReviewId, ReviewOpinion, ReviewRequestTarget, ReviewVerdict};
pub use snapshot::{PullRequestSnapshot, Snapshot};

use crate::open_target::OpenTargetError;

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PullRequestError {
    #[error("expected at least one failed check")]
    EmptyFailedChecks,
    #[error("empty check name")]
    EmptyCheckName,
    #[error("duplicate pull request reference")]
    DuplicatePullRequest,
    #[error(transparent)]
    ChecksTab(#[from] OpenTargetError),
}
