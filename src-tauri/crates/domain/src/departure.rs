use crate::{
    identity::{Actor, PullRequestRef, Viewer},
    pull_request::{PullRequestSnapshot, Snapshot},
    time::Timestamp,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DepartureOutcome {
    Merged,
    Closed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Departure {
    reference: PullRequestRef,
    outcome: DepartureOutcome,
    by: Option<Actor>,
}

impl Departure {
    pub fn new(reference: PullRequestRef, outcome: DepartureOutcome, by: Option<Actor>) -> Self {
        Self {
            reference,
            outcome,
            by,
        }
    }

    pub fn reference(&self) -> &PullRequestRef {
        &self.reference
    }

    pub fn outcome(&self) -> DepartureOutcome {
        self.outcome
    }

    pub fn by(&self) -> Option<&Actor> {
        self.by.as_ref()
    }
}

/// Each search's oldest readable update time, or None if the search did not reach
/// its limit or no update time could be read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SearchCutoffs {
    authored: Option<Timestamp>,
    requested: Option<Timestamp>,
    reviewed: Option<Timestamp>,
}

impl SearchCutoffs {
    pub fn new(
        authored: Option<Timestamp>,
        requested: Option<Timestamp>,
        reviewed: Option<Timestamp>,
    ) -> Self {
        Self {
            authored,
            requested,
            reviewed,
        }
    }

    /// True when every search that could have listed the entry has a cutoff
    /// later than its previous update time.
    pub fn fell_off(&self, previous: &PullRequestSnapshot, viewer: &Viewer) -> bool {
        let older =
            |cutoff: Option<Timestamp>| cutoff.is_some_and(|time| previous.updated_at() < time);
        if previous.author().login() == viewer.account().login() {
            return older(self.authored);
        }
        match (
            !previous.review_requests().is_empty(),
            previous.viewer_latest_review().is_some(),
        ) {
            (true, false) => older(self.requested),
            (false, true) => older(self.reviewed),
            // With both signals or neither, either search could have included it.
            _ => older(self.requested) && older(self.reviewed),
        }
    }
}

/// Missing references that did not fall off a search, in reference order.
pub fn lookup_candidates<'a>(
    previous: &'a Snapshot,
    current: &Snapshot,
    cutoffs: &SearchCutoffs,
    viewer: &Viewer,
) -> Vec<&'a PullRequestRef> {
    previous
        .pull_requests()
        .iter()
        .filter(|(reference, entry)| {
            !current.pull_requests().contains_key(*reference) && !cutoffs.fell_off(entry, viewer)
        })
        .map(|(reference, _)| reference)
        .collect()
}
