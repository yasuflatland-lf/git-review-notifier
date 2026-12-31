use crate::{
    identity::{PullRequestRef, Viewer},
    pull_request::{PullRequestSnapshot, Snapshot},
    time::Timestamp,
};

/// Whether a sync asked for a pull request's detail and how the request ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DetailRequest {
    NotNeeded,
    Succeeded,
    Failed,
}

/// What one sync learned about one listed pull request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refresh {
    reference: PullRequestRef,
    detail: DetailRequest,
    entry: Option<PullRequestSnapshot>,
}

impl Refresh {
    pub fn current(entry: PullRequestSnapshot, detail: DetailRequest) -> Self {
        Self {
            reference: entry.reference().clone(),
            detail,
            entry: Some(entry),
        }
    }

    pub fn unreadable(reference: PullRequestRef, detail: DetailRequest) -> Self {
        Self {
            reference,
            detail,
            entry: None,
        }
    }

    pub fn detail(&self) -> DetailRequest {
        self.detail
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum RefreshError {
    #[error("every detail request failed")]
    AllDetailsFailed,
    #[error("duplicate pull request")]
    DuplicatePullRequest,
}

/// Builds a snapshot from the listed pull requests, keeping previous entries
/// for those the sync could not read.
pub fn assemble(
    fetched_at: Timestamp,
    viewer: Viewer,
    previous: Option<&Snapshot>,
    refreshes: Vec<Refresh>,
) -> Result<Snapshot, RefreshError> {
    let failures = refreshes
        .iter()
        .filter(|r| r.detail == DetailRequest::Failed)
        .count();
    if failures > 0
        && (previous.is_none() || failures > 1)
        && !refreshes
            .iter()
            .any(|r| r.detail == DetailRequest::Succeeded)
    {
        return Err(RefreshError::AllDetailsFailed);
    }

    let entries = refreshes
        .into_iter()
        .filter_map(|refresh| {
            refresh
                .entry
                .or_else(|| previous?.pull_requests().get(&refresh.reference).cloned())
        })
        .collect();
    Snapshot::new(fetched_at, viewer, entries).map_err(|_| RefreshError::DuplicatePullRequest)
}
