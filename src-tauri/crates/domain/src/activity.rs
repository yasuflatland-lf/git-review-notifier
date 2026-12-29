use std::{collections::BTreeMap, mem::discriminant};

use crate::{
    attention::{Attention, AttentionCategory},
    error::ValueError,
    identity::{Actor, ActorKind, Login, PullRequestRef, Viewer},
    merge_readiness::{Blocker, MergeReadiness},
    open_target::OpenTarget,
    pull_request::{Comment, PullRequestSnapshot, ReviewVerdict},
    settings::{KnownBots, MutedRepositories},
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

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Derivation {
    pub events: Vec<ActivityEvent>,
    pub summary: Option<AbsenceSummary>,
    pub event_times: BTreeMap<PullRequestRef, Timestamp>,
}

const ABSENCE_THRESHOLD_MILLIS: i64 = 5 * 60 * 1_000;

/// Compare evaluated snapshots, retaining activity times even during an absence.
pub fn derive(
    previous: Option<Previous<'_>>,
    current: &[Evaluated<'_>],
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
            summary: AbsenceSummary::new(counted as u32).ok(),
            ..Default::default()
        };
    };

    let by_ref: BTreeMap<_, _> = previous
        .items
        .iter()
        .map(|item| (item.pull_request.reference(), item))
        .collect();
    let viewer = viewer.account().login();
    let mut events = Vec::new();
    for item in current {
        let pr = item.pull_request;
        let old = by_ref.get(pr.reference()).copied();
        let before = old.and_then(Evaluated::category);
        let after = item.category();
        if pr.author().login() == viewer {
            discussion_events(item, old.map(|o| o.pull_request), viewer, bots, &mut events);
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
        }
    }

    events.sort_by_key(ActivityEvent::time);
    // Later events overwrite earlier times for the same pull request.
    let mut event_times = BTreeMap::new();
    for event in &events {
        event_times.insert(event.reference.clone(), event.time);
    }
    let mut summary = None;
    if now.millis().saturating_sub(previous.fetched_at.millis()) >= ABSENCE_THRESHOLD_MILLIS {
        let count = events
            .iter()
            .filter(|event| {
                let reference = event.reference();
                !muted
                    .repositories()
                    .contains(&(reference.host().clone(), reference.repository().clone()))
            })
            .count();
        summary = AbsenceSummary::new(count as u32).ok();
        events.clear();
    }
    Derivation {
        events,
        summary,
        event_times,
    }
}

struct Replies<'a> {
    oldest: &'a Comment,
    newest: Timestamp,
    count: u32,
}

fn discussion_events(
    item: &Evaluated<'_>,
    previous: Option<&PullRequestSnapshot>,
    viewer: &Login,
    bots: &KnownBots,
    events: &mut Vec<ActivityEvent>,
) {
    let pr = item.pull_request;
    let included = |actor: &Actor| {
        actor.login() != viewer
            && (actor.kind() == ActorKind::Human || bots.bots().get(actor.login()) == Some(&true))
    };
    let mut replies = BTreeMap::new();
    for comment in pr
        .unresolved_thread_comments()
        .iter()
        .chain(pr.top_level_comments())
    {
        if previous.is_some_and(|old| old.seen_comments().contains(comment.id()))
            || !included(comment.author())
        {
            continue;
        }
        let group = replies.entry(comment.author().login()).or_insert(Replies {
            oldest: comment,
            newest: comment.time(),
            count: 0,
        });
        group.count += 1;
        if comment.time() < group.oldest.time() {
            group.oldest = comment;
        }
        group.newest = group.newest.max(comment.time());
    }
    for group in replies.values() {
        events.push(item.event(
            EventKind::Replied(group.count),
            Some(group.oldest.author()),
            group.oldest.target(),
            group.newest,
        ));
    }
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
                Blocked(blockers) => blockers.items(),
                _ => &[],
            };
            let blocker = current.items().iter().find(|&candidate| {
                !old.iter()
                    .any(|b| discriminant(b) == discriminant(candidate))
            })?;
            let target = match blocker {
                Blocker::FailedChecks(checks) => checks.items()[0].target(),
                _ => target,
            };
            Some(item.event(EventKind::BecameBlocked(blocker.clone()), None, target, now))
        }
        _ => None,
    }
}
