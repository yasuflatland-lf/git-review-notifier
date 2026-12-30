use crate::{
    attention::MutedRepositories,
    error::ValueError,
    identity::{Account, PullRequestRef},
    merge_readiness::MergeReadiness,
    pull_request::Snapshot,
    time::Timestamp,
};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrackedPullRequests {
    account: Account,
    snapshot: Option<Snapshot>,
    panel_closed_at: Option<Timestamp>,
    readiness: BTreeMap<PullRequestRef, MergeReadiness>,
    event_times: BTreeMap<PullRequestRef, Timestamp>,
}

impl TrackedPullRequests {
    pub fn new(account: Account) -> Self {
        Self {
            account,
            snapshot: None,
            panel_closed_at: None,
            readiness: BTreeMap::new(),
            event_times: BTreeMap::new(),
        }
    }

    pub fn record_sync(
        &mut self,
        snapshot: Snapshot,
        readiness: BTreeMap<PullRequestRef, MergeReadiness>,
        event_times: BTreeMap<PullRequestRef, Timestamp>,
    ) -> Result<(), ValueError> {
        if snapshot.viewer().account() != &self.account {
            return Err(ValueError::ViewerMismatch);
        }
        self.readiness.extend(readiness);
        for (reference, time) in event_times {
            self.event_times
                .entry(reference)
                .and_modify(|previous| *previous = (*previous).max(time))
                .or_insert(time);
        }
        self.readiness
            .retain(|reference, _| snapshot.pull_requests().contains_key(reference));
        self.event_times
            .retain(|reference, _| snapshot.pull_requests().contains_key(reference));
        self.snapshot = Some(snapshot);
        Ok(())
    }

    pub fn record_panel_closed(&mut self, at: Timestamp) {
        self.panel_closed_at = Some(at);
    }

    pub fn has_new_activity(&self, reference: &PullRequestRef) -> bool {
        self.event_times
            .get(reference)
            .is_some_and(|time| self.panel_closed_at.is_none_or(|closed| *time > closed))
    }

    /// True when a pull request outside the muted repositories has new activity.
    pub fn has_unmuted_new_activity(&self, muted: &MutedRepositories) -> bool {
        self.event_times
            .keys()
            .any(|reference| self.has_new_activity(reference) && !muted.contains(reference))
    }

    pub fn account(&self) -> &Account {
        &self.account
    }

    pub fn snapshot(&self) -> Option<&Snapshot> {
        self.snapshot.as_ref()
    }

    pub fn panel_closed_at(&self) -> Option<Timestamp> {
        self.panel_closed_at
    }

    pub fn readiness(&self) -> &BTreeMap<PullRequestRef, MergeReadiness> {
        &self.readiness
    }

    pub fn event_times(&self) -> &BTreeMap<PullRequestRef, Timestamp> {
        &self.event_times
    }
}
