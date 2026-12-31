use crate::{
    activity::Evaluated,
    attention::{self, Attention, MutedRepositories},
    display::DisplayItem,
    identity::{Account, KnownBots, PullRequestRef},
    merge_readiness::{self, MergeReadiness},
    pull_request::{PullRequestSnapshot, Snapshot},
    time::Timestamp,
};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum TrackingError {
    #[error("snapshot viewer does not match account")]
    ViewerMismatch,
}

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

    /// Evaluates and classifies each fetched pull request using its stored readiness as history.
    /// Returns `TrackingError::ViewerMismatch` if the snapshot belongs to another account.
    pub fn evaluate_fetched<'a>(
        &self,
        snapshot: &'a Snapshot,
        bots: &KnownBots,
        muted: &MutedRepositories,
    ) -> Result<Vec<Evaluated<'a>>, TrackingError> {
        if snapshot.viewer().account() != &self.account {
            return Err(TrackingError::ViewerMismatch);
        }
        Ok(snapshot
            .pull_requests()
            .iter()
            .map(|(reference, pr)| {
                let readiness = merge_readiness::evaluate(pr, self.readiness.get(reference));
                let attention = attention::classify(pr, snapshot.viewer(), bots, muted, &readiness);
                Evaluated {
                    pull_request: pr,
                    attention,
                    readiness,
                }
            })
            .collect())
    }

    fn stored_items<'a>(
        &'a self,
        bots: &KnownBots,
        muted: &MutedRepositories,
    ) -> impl Iterator<
        Item = (
            &'a PullRequestSnapshot,
            &'a MergeReadiness,
            Option<Attention>,
        ),
    > {
        self.snapshot.iter().flat_map(move |snapshot| {
            snapshot
                .pull_requests()
                .iter()
                .filter_map(move |(reference, pr)| {
                    let readiness = self.readiness.get(reference)?;
                    let attention =
                        attention::classify(pr, snapshot.viewer(), bots, muted, readiness);
                    Some((pr, readiness, attention))
                })
        })
    }

    /// Classifies stored pull requests that have a recorded readiness.
    /// Returns an empty list when there is no stored snapshot.
    pub fn evaluate_stored(
        &self,
        bots: &KnownBots,
        muted: &MutedRepositories,
    ) -> Vec<Evaluated<'_>> {
        self.stored_items(bots, muted)
            .map(|(pull_request, readiness, attention)| Evaluated {
                pull_request,
                attention,
                readiness: readiness.clone(),
            })
            .collect()
    }

    /// Lists classified pull requests with their stored readiness and new-activity flag.
    /// Returns an empty map when there is no stored snapshot.
    pub fn display_items(
        &self,
        bots: &KnownBots,
        muted: &MutedRepositories,
    ) -> BTreeMap<&PullRequestRef, DisplayItem<'_>> {
        self.stored_items(bots, muted)
            .filter_map(|(pull_request, readiness, attention)| {
                let reference = pull_request.reference();
                Some((
                    reference,
                    DisplayItem {
                        pull_request,
                        attention: attention?,
                        readiness,
                        has_new_activity: self.has_new_activity(reference),
                    },
                ))
            })
            .collect()
    }

    pub fn record_sync(
        &mut self,
        snapshot: Snapshot,
        readiness: BTreeMap<PullRequestRef, MergeReadiness>,
        event_times: BTreeMap<PullRequestRef, Timestamp>,
    ) -> Result<(), TrackingError> {
        if snapshot.viewer().account() != &self.account {
            return Err(TrackingError::ViewerMismatch);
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
