use std::{collections::BTreeMap, mem::discriminant};

use crate::{
    attention::{self, Attention, AttentionCategory, MutedRepositories},
    departure::{Departure, DepartureOutcome},
    error::ValueError,
    identity::{Actor, KnownBots, Login, PullRequestRef, Viewer},
    merge_readiness::{Blocker, Blockers, MergeReadiness, early_blockers},
    open_target::OpenTarget,
    pull_request::{Comment, PullRequestSnapshot, ReviewVerdict},
    time::Timestamp,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EventKind {
    ReviewRequested,
    Replied(u32),
    ChangesRequested(u32),
    Approved(MergeReadiness),
    Merged(Ownership),
    Closed,
    BecameMergeable,
    BecameBlocked(Blocker, ApprovalStatus),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ownership {
    Viewer,
    Other(Actor),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApprovalStatus {
    BeforeApproval,
    Approved,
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

#[derive(Clone, Debug)]
pub struct Evaluated<'a> {
    pub pull_request: &'a PullRequestSnapshot,
    pub attention: Option<Attention>,
    pub readiness: MergeReadiness,
}

impl Evaluated<'_> {
    fn category(&self) -> Option<AttentionCategory> {
        self.attention.as_ref().map(Attention::category)
    }

    fn event(
        &self,
        kind: EventKind,
        actor: Option<&Actor>,
        target: &OpenTarget,
        time: Timestamp,
    ) -> ActivityEvent {
        ActivityEvent::new(
            kind,
            self.pull_request.reference().clone(),
            self.pull_request.title().into(),
            actor.cloned(),
            target.clone(),
            time,
        )
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Previous<'a> {
    pub items: &'a [Evaluated<'a>],
    pub fetched_at: Timestamp,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Derivation {
    events: Vec<ActivityEvent>,
    summary: Option<AbsenceSummary>,
    event_times: BTreeMap<PullRequestRef, Timestamp>,
}

impl Derivation {
    /// Empty on first sync. After an absence only departures remain.
    pub fn events(&self) -> &[ActivityEvent] {
        &self.events
    }

    pub fn summary(&self) -> Option<&AbsenceSummary> {
        self.summary.as_ref()
    }

    pub fn event_times(&self) -> &BTreeMap<PullRequestRef, Timestamp> {
        &self.event_times
    }

    pub fn into_event_times(self) -> BTreeMap<PullRequestRef, Timestamp> {
        self.event_times
    }
}

const ABSENCE_THRESHOLD_MILLIS: i64 = 5 * 60 * 1_000;

/// Compare evaluated snapshots, retaining activity times even during an absence.
pub fn derive(
    previous: Option<Previous<'_>>,
    current: &[Evaluated<'_>],
    departures: &[Departure],
    viewer: &Viewer,
    bots: &KnownBots,
    muted: &MutedRepositories,
    now: Timestamp,
) -> Derivation {
    let Some(previous) = previous else {
        let counted = current
            .iter()
            .filter(|item| item.attention.as_ref().is_some_and(Attention::counted))
            .count();
        return Derivation {
            events: Vec::new(),
            summary: AbsenceSummary::new(counted as u32).ok(),
            event_times: BTreeMap::new(),
        };
    };

    let by_ref: BTreeMap<_, _> = previous
        .items
        .iter()
        .map(|item| (item.pull_request.reference(), item))
        .collect();
    let login = viewer.account().login();
    let mut events = Vec::new();
    for item in current {
        let pr = item.pull_request;
        let old = by_ref.get(pr.reference()).copied();
        let before = old.and_then(Evaluated::category);
        let after = item.category();
        let viewer_is_author = attention::viewer_is_author(pr, viewer);
        if viewer_is_author {
            discussion_events(item, old.map(|o| o.pull_request), login, bots, &mut events);
        } else if after == Some(AttentionCategory::ReviewFollowUp)
            && let Some(old) = old
        {
            reply_events(
                item,
                Some(old.pull_request),
                attention::follow_up_replies(pr, viewer, bots),
                &mut events,
            );
        } else if after == Some(AttentionCategory::Review) && before != after {
            events.push(item.event(
                EventKind::ReviewRequested,
                Some(pr.author()),
                pr.target(),
                now,
            ));
        }
        if let Some(old) = old
            && before == Some(AttentionCategory::Approved)
            && after == before
        {
            events.extend(readiness_event(&old.readiness, item, now));
        } else if viewer_is_author
            && after != Some(AttentionCategory::Approved)
            && let Some(current) = early_blockers(pr, &item.readiness)
            && attention::standing_approvals(pr, bots).is_empty()
        {
            let previous = old.and_then(|o| early_blockers(o.pull_request, &o.readiness));
            events.extend(blocker_event(
                previous.as_ref(),
                &current,
                ApprovalStatus::BeforeApproval,
                item,
                now,
            ));
        }
    }

    events.sort_by_key(ActivityEvent::time);
    let mut event_times = BTreeMap::new();
    for event in &events {
        event_times.insert(event.reference.clone(), now);
    }
    let mut summary = None;
    if now.millis().saturating_sub(previous.fetched_at.millis()) >= ABSENCE_THRESHOLD_MILLIS {
        let count = events
            .iter()
            .filter(|event| !muted.contains(event.reference()))
            .count();
        summary = AbsenceSummary::new(count as u32).ok();
        events.clear();
    }
    // Departures have no row to mark and stay separate from the absence count.
    for departure in departures {
        event_times.remove(departure.reference());
        if let Some(old) = by_ref.get(departure.reference())
            && let Some(event) = departure_event(old, departure, viewer, now)
        {
            events.push(event);
        }
    }
    Derivation {
        events,
        summary,
        event_times,
    }
}

fn departure_event(
    old: &Evaluated<'_>,
    departure: &Departure,
    viewer: &Viewer,
    now: Timestamp,
) -> Option<ActivityEvent> {
    if departure
        .by()
        .is_some_and(|actor| actor.login() == viewer.account().login())
    {
        return None;
    }
    let pr = old.pull_request;
    let kind = match (departure.outcome(), attention::viewer_is_author(pr, viewer)) {
        (DepartureOutcome::Merged, true) => EventKind::Merged(Ownership::Viewer),
        (DepartureOutcome::Closed, true) => EventKind::Closed,
        (DepartureOutcome::Merged, false)
            if matches!(
                old.category(),
                Some(AttentionCategory::Review | AttentionCategory::ReviewFollowUp)
            ) =>
        {
            EventKind::Merged(Ownership::Other(pr.author().clone()))
        }
        _ => return None,
    };
    Some(old.event(kind, departure.by(), pr.target(), now))
}

struct Replies<'a> {
    oldest: &'a Comment,
    count: u32,
}

fn reply_events<'a>(
    item: &Evaluated<'_>,
    previous: Option<&PullRequestSnapshot>,
    comments: impl IntoIterator<Item = &'a Comment>,
    events: &mut Vec<ActivityEvent>,
) -> BTreeMap<&'a Login, Replies<'a>> {
    let mut replies = BTreeMap::new();
    for comment in comments {
        if previous.is_some_and(|old| old.seen_comments().contains(comment.id())) {
            continue;
        }
        let group = replies.entry(comment.author().login()).or_insert(Replies {
            oldest: comment,
            count: 0,
        });
        group.count += 1;
        if comment.time() < group.oldest.time() {
            group.oldest = comment;
        }
    }
    for group in replies.values() {
        events.push(item.event(
            EventKind::Replied(group.count),
            Some(group.oldest.author()),
            group.oldest.target(),
            group.oldest.time(),
        ));
    }
    replies
}

fn discussion_events(
    item: &Evaluated<'_>,
    previous: Option<&PullRequestSnapshot>,
    viewer: &Login,
    bots: &KnownBots,
    events: &mut Vec<ActivityEvent>,
) {
    let pr = item.pull_request;
    let included = |actor: &Actor| actor.login() != viewer && bots.treats_as_human(actor);
    let comments = pr
        .unresolved_threads()
        .iter()
        .map(|thread| thread.last_comment())
        .chain(pr.top_level_comments())
        .filter(|comment| included(comment.author()));
    let replies = reply_events(item, previous, comments, events);
    for review in pr.opinions() {
        if previous.is_some_and(|old| old.seen_reviews().contains(review.id()))
            || !included(review.reviewer())
        {
            continue;
        }
        let (kind, target) = match review.verdict() {
            ReviewVerdict::Approved => (EventKind::Approved(item.readiness.clone()), pr.target()),
            ReviewVerdict::ChangesRequested => {
                let count = replies
                    .get(review.reviewer().login())
                    .map_or(0, |group| group.count);
                (EventKind::ChangesRequested(count), review.target())
            }
        };
        events.push(item.event(kind, Some(review.reviewer()), target, review.time()));
    }
}

fn readiness_event(
    previous: &MergeReadiness,
    item: &Evaluated<'_>,
    now: Timestamp,
) -> Option<ActivityEvent> {
    use MergeReadiness::*;
    let target = item.pull_request.target();
    match (previous, &item.readiness) {
        (Blocked(_) | Waiting(_), Ready { .. }) => {
            Some(item.event(EventKind::BecameMergeable, None, target, now))
        }
        (_, Blocked(current)) => {
            let old = match previous {
                Blocked(blockers) => Some(blockers),
                _ => None,
            };
            blocker_event(old, current, ApprovalStatus::Approved, item, now)
        }
        _ => None,
    }
}

fn blocker_event(
    previous: Option<&Blockers>,
    current: &Blockers,
    approval: ApprovalStatus,
    item: &Evaluated<'_>,
    now: Timestamp,
) -> Option<ActivityEvent> {
    let old = previous.map_or(&[][..], Blockers::items);
    let blocker = current.items().iter().find(|&candidate| {
        !old.iter()
            .any(|b| discriminant(b) == discriminant(candidate))
    })?;
    let target = blocker.open_target(item.pull_request);
    Some(item.event(
        EventKind::BecameBlocked(blocker.clone(), approval),
        None,
        target,
        now,
    ))
}
