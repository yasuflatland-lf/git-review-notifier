use crate::identity::{Actor, PullRequestRef};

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
