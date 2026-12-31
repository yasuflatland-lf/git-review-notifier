use crate::{identity::Actor, open_target::OpenTarget, time::Timestamp};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReviewId {
    value: String,
}

impl ReviewId {
    pub fn new(value: String) -> Self {
        Self { value }
    }

    pub fn value(&self) -> &str {
        &self.value
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReviewRequestTarget {
    Me,
    Team,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReviewVerdict {
    Approved,
    ChangesRequested,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewOpinion {
    id: ReviewId,
    reviewer: Actor,
    verdict: ReviewVerdict,
    time: Timestamp,
    target: OpenTarget,
}

impl ReviewOpinion {
    pub fn new(
        id: ReviewId,
        reviewer: Actor,
        verdict: ReviewVerdict,
        time: Timestamp,
        target: OpenTarget,
    ) -> Self {
        Self {
            id,
            reviewer,
            verdict,
            time,
            target,
        }
    }

    pub fn id(&self) -> &ReviewId {
        &self.id
    }

    pub fn reviewer(&self) -> &Actor {
        &self.reviewer
    }

    pub fn verdict(&self) -> ReviewVerdict {
        self.verdict
    }

    pub fn time(&self) -> Timestamp {
        self.time
    }

    pub fn target(&self) -> &OpenTarget {
        &self.target
    }
}
