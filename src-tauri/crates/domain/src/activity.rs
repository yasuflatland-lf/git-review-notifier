use crate::{
    error::ValueError,
    identity::{Actor, PullRequestRef},
    merge_readiness::{Blocker, MergeReadiness},
    open_target::OpenTarget,
    time::Timestamp,
};
/// ```
/// use grn_domain::activity::EventKind;
/// EventKind::Replied(0);
/// EventKind::ChangesRequested(0);
/// ```
/// ```compile_fail,E0600
/// use grn_domain::activity::EventKind;
/// EventKind::Replied(-1);
/// ```
/// ```compile_fail,E0600
/// use grn_domain::activity::EventKind;
/// EventKind::ChangesRequested(-1);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EventKind {
    ReviewRequested,
    Replied(u32),
    ChangesRequested(u32),
    Approved(MergeReadiness),
    BecameMergeable,
    BecameBlocked(Blocker),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActivityEvent {
    kind: EventKind,
    reference: PullRequestRef,
    title: String,
    actor: Option<Actor>,
    target: OpenTarget,
    time: Timestamp,
}

impl ActivityEvent {
    pub fn new(
        kind: EventKind,
        reference: PullRequestRef,
        title: String,
        actor: Option<Actor>,
        target: OpenTarget,
        time: Timestamp,
    ) -> Self {
        Self {
            kind,
            reference,
            title,
            actor,
            target,
            time,
        }
    }

    pub fn kind(&self) -> &EventKind {
        &self.kind
    }

    pub fn reference(&self) -> &PullRequestRef {
        &self.reference
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn actor(&self) -> Option<&Actor> {
        self.actor.as_ref()
    }

    pub fn target(&self) -> &OpenTarget {
        &self.target
    }

    pub fn time(&self) -> Timestamp {
        self.time
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AbsenceSummary {
    event_count: u32,
}

impl AbsenceSummary {
    pub fn new(event_count: u32) -> Result<Self, ValueError> {
        if event_count == 0 {
            return Err(ValueError::EmptyAbsenceSummary);
        }
        Ok(Self { event_count })
    }

    pub fn event_count(&self) -> u32 {
        self.event_count
    }
}
