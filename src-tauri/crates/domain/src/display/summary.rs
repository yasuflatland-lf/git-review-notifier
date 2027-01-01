use super::{ActorActivity, ActorLine, StatusLine};
use crate::{
    identity::Actor,
    marked_text::MarkedText,
    merge_readiness::{Blocker, MergeReadiness},
    open_target::OpenTarget,
    pull_request::ReviewRequestTarget,
    time::Timestamp,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RowSignal {
    Status(MergeReadiness),
    ChangesRequested,
    Replied { unanswered_comments: u32 },
    ReviewRequested(ReviewRequestTarget),
    Approved,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowSummary {
    signal: RowSignal,
    blockers: Vec<Blocker>,
    lead: Option<(Actor, MarkedText)>,
    others: usize,
    time: Timestamp,
    target: OpenTarget,
}

impl RowSummary {
    pub fn signal(&self) -> &RowSignal {
        &self.signal
    }
    pub fn blockers(&self) -> &[Blocker] {
        &self.blockers
    }
    pub fn lead(&self) -> Option<&(Actor, MarkedText)> {
        self.lead.as_ref()
    }
    pub fn others(&self) -> usize {
        self.others
    }
    pub fn time(&self) -> Timestamp {
        self.time
    }
    pub fn target(&self) -> &OpenTarget {
        &self.target
    }
}

pub(super) fn summarize(
    lines: &[ActorLine],
    status: Option<&StatusLine>,
    updated_at: Timestamp,
) -> Option<RowSummary> {
    let newest = lines.first();
    if let Some(status) = status
        && newest.is_none_or(|line| matches!(line.activity(), ActorActivity::Approved { .. }))
    {
        let approval =
            newest.filter(|_| matches!(status.readiness(), MergeReadiness::Ready { .. }));
        let approvers = approval.map_or(&[][..], ActorLine::actors);
        return Some(RowSummary {
            signal: RowSignal::Status(status.readiness().clone()),
            blockers: vec![],
            lead: approvers.first().cloned(),
            others: approvers.len().saturating_sub(1),
            time: approval.map_or(updated_at, ActorLine::time),
            target: status.target().clone(),
        });
    }

    let newest = newest?;
    let line = lines
        .iter()
        .find(|line| matches!(line.activity(), ActorActivity::ChangesRequested { .. }))
        .unwrap_or(newest);
    let signal = match line.activity() {
        ActorActivity::ChangesRequested { .. } => RowSignal::ChangesRequested,
        ActorActivity::Replied {
            unanswered_comments,
            ..
        } => RowSignal::Replied {
            unanswered_comments: *unanswered_comments,
        },
        ActorActivity::ReviewRequested { from, .. } => RowSignal::ReviewRequested(*from),
        ActorActivity::Approved { .. } => RowSignal::Approved,
    };
    Some(RowSummary {
        blockers: match (&signal, status.map(StatusLine::readiness)) {
            (
                RowSignal::ChangesRequested | RowSignal::Replied { .. },
                Some(MergeReadiness::Blocked(blockers)),
            ) => blockers.items().to_vec(),
            _ => vec![],
        },
        signal,
        lead: line.actors().first().cloned(),
        // Actor lines already group activity by person.
        others: lines.iter().flat_map(ActorLine::actors).count() - 1,
        time: newest.time(),
        target: line.target().clone(),
    })
}
