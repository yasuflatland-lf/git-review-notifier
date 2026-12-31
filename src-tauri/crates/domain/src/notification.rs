use crate::{
    activity::{AbsenceSummary, ActivityEvent, ApprovalStatus, EventKind, Ownership},
    attention::{Action, MutedRepositories},
    grouping::GroupKey,
    identity::{Actor, ActorKind, PullRequestRef, RepositoryName},
    merge_readiness::{Blocker, MergeReadiness},
    open_target::OpenTarget,
    update::{AppVersion, release_page},
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notification {
    content: NotificationContent,
    target: NotificationTarget,
}

impl Notification {
    /// `first` is the heaviest action. The target is the place the banner opens.
    pub fn pull_request_activity(
        reference: PullRequestRef,
        title: String,
        first: (Actor, Action),
        rest: Vec<(Actor, Action)>,
        detail: ActivityDetail,
        target: OpenTarget,
    ) -> Self {
        let actions = std::iter::once(first).chain(rest).collect();
        Self {
            content: NotificationContent::PullRequestActivity {
                reference,
                title,
                actions,
                detail,
            },
            target: NotificationTarget::Open(target),
        }
    }

    pub fn became_mergeable(reference: PullRequestRef, title: String, target: OpenTarget) -> Self {
        Self {
            content: NotificationContent::BecameMergeable { reference, title },
            target: NotificationTarget::Open(target),
        }
    }

    pub fn became_blocked(
        reference: PullRequestRef,
        title: String,
        blocker: Blocker,
        approval: ApprovalStatus,
        target: OpenTarget,
    ) -> Self {
        Self {
            content: NotificationContent::BecameBlocked {
                reference,
                title,
                blocker,
                approval,
            },
            target: NotificationTarget::Open(target),
        }
    }

    /// Opens the panel.
    pub fn review_requests(actor: Actor, count: u32, scope: ReviewRequestScope) -> Self {
        Self {
            content: NotificationContent::ReviewRequests {
                actor,
                count,
                scope,
            },
            target: NotificationTarget::Panel,
        }
    }

    /// Opens the panel.
    pub fn absence_summary(summary: AbsenceSummary) -> Self {
        Self {
            content: NotificationContent::AbsenceSummary(summary),
            target: NotificationTarget::Panel,
        }
    }

    pub fn update_available(version: AppVersion) -> Notification {
        Self {
            target: NotificationTarget::Open(release_page(&version)),
            content: NotificationContent::UpdateAvailable(version),
        }
    }

    pub fn content(&self) -> &NotificationContent {
        &self.content
    }

    pub fn icon(&self) -> NotificationIcon {
        match &self.content {
            NotificationContent::PullRequestActivity { actions, .. } => match actions[0].1 {
                Action::Approved => NotificationIcon::Approved,
                Action::Replied => NotificationIcon::Reply,
                Action::ReviewRequested | Action::ChangesRequested => NotificationIcon::PullRequest,
            },
            NotificationContent::Merged { .. } | NotificationContent::BecameMergeable { .. } => {
                NotificationIcon::Mergeable
            }
            NotificationContent::Closed { .. }
            | NotificationContent::MoreDepartures(_)
            | NotificationContent::BecameBlocked { .. }
            | NotificationContent::ReviewRequests { .. }
            | NotificationContent::AbsenceSummary(_)
            | NotificationContent::UpdateAvailable(_) => NotificationIcon::PullRequest,
        }
    }

    pub fn target(&self) -> &NotificationTarget {
        &self.target
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotificationIcon {
    Approved,
    Mergeable,
    Reply,
    PullRequest,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotificationTarget {
    Open(OpenTarget),
    Panel,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActivityDetail {
    Repository(RepositoryName),
    CommentCount(u32),
    MergeReadiness(MergeReadiness),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReviewRequestScope {
    Group(GroupKey, RepositoryName),
    Repository(RepositoryName),
    Repositories(u32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotificationContent {
    PullRequestActivity {
        reference: PullRequestRef,
        title: String,
        actions: Vec<(Actor, Action)>,
        detail: ActivityDetail,
    },
    BecameMergeable {
        reference: PullRequestRef,
        title: String,
    },
    BecameBlocked {
        reference: PullRequestRef,
        title: String,
        blocker: Blocker,
        approval: ApprovalStatus,
    },
    ReviewRequests {
        actor: Actor,
        count: u32,
        scope: ReviewRequestScope,
    },
    Merged {
        reference: PullRequestRef,
        title: String,
        by: Option<Actor>,
        ownership: Ownership,
    },
    Closed {
        reference: PullRequestRef,
        title: String,
        by: Option<Actor>,
    },
    MoreDepartures(u32),
    AbsenceSummary(AbsenceSummary),
    UpdateAvailable(AppVersion),
}

/// The first line of a notification, before it is put into words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Headline<'a> {
    /// One person acted. Batched review requests use this with `Action::ReviewRequested`.
    Acted {
        actor: &'a Actor,
        action: Action,
    },
    /// Two people acted, heaviest first.
    TwoActed {
        first: (&'a Actor, Action),
        second: (&'a Actor, Action),
    },
    /// Three or more people acted. `others` counts the people after the first.
    ActedWithOthers {
        actor: &'a Actor,
        others: usize,
    },
    BecameMergeable,
    ChecksFailed,
    Conflicts,
    NoLongerMergeable,
    /// A person merged the viewer's pull request.
    MergedBy(&'a Actor),
    /// The viewer's pull request was merged by a bot or an unknown actor.
    Merged,
    /// Another person's pull request was merged. The actor is its author.
    OtherAuthorMerged(&'a Actor),
    /// A person closed the viewer's pull request.
    ClosedBy(&'a Actor),
    /// The viewer's pull request was closed by a bot or an unknown actor.
    Closed,
    MoreDepartures(u32),
    AbsenceSummary(&'a AbsenceSummary),
    UpdateAvailable(&'a AppVersion),
}

impl NotificationContent {
    /// `None` only for pull request activity with no action.
    pub fn headline(&self) -> Option<Headline<'_>> {
        Some(match self {
            Self::PullRequestActivity { actions, .. } => match actions.as_slice() {
                [] => return None,
                [(actor, action)] => Headline::Acted {
                    actor,
                    action: *action,
                },
                [(a, first), (b, second)] => Headline::TwoActed {
                    first: (a, *first),
                    second: (b, *second),
                },
                [(actor, _), others @ ..] => Headline::ActedWithOthers {
                    actor,
                    others: others.len(),
                },
            },
            Self::ReviewRequests { actor, .. } => Headline::Acted {
                actor,
                action: Action::ReviewRequested,
            },
            Self::BecameMergeable { .. } => Headline::BecameMergeable,
            Self::BecameBlocked {
                approval, blocker, ..
            } => match (approval, blocker) {
                (ApprovalStatus::BeforeApproval, Blocker::FailedChecks(_)) => {
                    Headline::ChecksFailed
                }
                (ApprovalStatus::BeforeApproval, Blocker::Conflict) => Headline::Conflicts,
                _ => Headline::NoLongerMergeable,
            },
            Self::Merged {
                ownership: Ownership::Other(author),
                ..
            } => Headline::OtherAuthorMerged(author),
            Self::Merged { by, .. } => {
                human(by.as_ref()).map_or(Headline::Merged, Headline::MergedBy)
            }
            Self::Closed { by, .. } => {
                human(by.as_ref()).map_or(Headline::Closed, Headline::ClosedBy)
            }
            Self::MoreDepartures(count) => Headline::MoreDepartures(*count),
            Self::AbsenceSummary(summary) => Headline::AbsenceSummary(summary),
            Self::UpdateAvailable(version) => Headline::UpdateAvailable(version),
        })
    }
}

fn human(actor: Option<&Actor>) -> Option<&Actor> {
    actor.filter(|actor| actor.kind() == ActorKind::Human)
}

pub fn batch(
    events: &[ActivityEvent],
    summary: Option<&AbsenceSummary>,
    muted: &MutedRepositories,
    groups: &BTreeMap<PullRequestRef, GroupKey>,
) -> Vec<Notification> {
    const LIMIT: usize = 5;
    let mut departed = BTreeSet::new();
    let mut departures = Vec::new();
    let mut visible = Vec::new();
    for event in events.iter().filter(|e| !muted.contains(e.reference())) {
        match event.kind() {
            EventKind::Merged(_) | EventKind::Closed => {
                if departed.insert(event.reference()) && departures.len() < LIMIT {
                    departures.push(departure_notification(event));
                }
            }
            EventKind::BecameMergeable | EventKind::BecameBlocked(..) => visible.push(event),
            _ if event.actor().is_some() => visible.push(event),
            _ => {}
        }
    }
    let mut result = if let Some(summary) = summary {
        vec![Notification::absence_summary(summary.clone())]
    } else {
        visible.retain(|e| !departed.contains(e.reference()));
        batch_activity(visible, groups)
    };
    result.extend(departures);
    if departed.len() > LIMIT {
        result.push(Notification {
            content: NotificationContent::MoreDepartures((departed.len() - LIMIT) as u32),
            target: NotificationTarget::Panel,
        });
    }
    result
}

fn departure_notification(event: &ActivityEvent) -> Notification {
    let reference = event.reference().clone();
    let title = event.title().to_owned();
    let by = event.actor().cloned();
    let content = match event.kind() {
        EventKind::Merged(ownership) => NotificationContent::Merged {
            reference,
            title,
            by,
            ownership: ownership.clone(),
        },
        EventKind::Closed => NotificationContent::Closed {
            reference,
            title,
            by,
        },
        _ => unreachable!("only departures reach this function"),
    };
    Notification {
        content,
        target: NotificationTarget::Open(event.target().clone()),
    }
}

fn batch_activity(
    mut visible: Vec<&ActivityEvent>,
    groups: &BTreeMap<PullRequestRef, GroupKey>,
) -> Vec<Notification> {
    // Stable sorts preserve input order for simultaneous events.
    visible.sort_by_key(|event| event.time());

    let mut requests = BTreeMap::new();
    for (index, event) in visible.iter().enumerate() {
        if let Some(actor) = requester(event) {
            let (_, _, refs) = requests
                .entry(actor.login())
                .or_insert_with(|| (index, actor, BTreeSet::new()));
            refs.insert(event.reference());
        }
    }
    requests.retain(|_, (_, _, refs)| refs.len() > 1);
    let mut result = Vec::new();
    for &(index, actor, ref refs) in requests.values() {
        result.push((
            index,
            Notification::review_requests(
                actor.clone(),
                refs.len() as u32,
                request_scope(refs, groups),
            ),
        ));
    }

    let mut by_pr = BTreeMap::new();
    for (index, event) in visible.into_iter().enumerate() {
        if let Some(actor) = requester(event)
            && requests.contains_key(actor.login())
        {
            continue;
        }
        let (_, items) = by_pr
            .entry(event.reference())
            .or_insert_with(|| (index, Vec::new()));
        items.push(event);
    }
    for (index, items) in by_pr.into_values() {
        result.push((index, pull_request_notification(&items)));
    }
    result.sort_unstable_by_key(|(index, _)| *index);
    result
        .into_iter()
        .map(|(_, notification)| notification)
        .collect()
}

fn requester(event: &ActivityEvent) -> Option<&Actor> {
    match event.kind() {
        EventKind::ReviewRequested => event.actor(),
        _ => None,
    }
}

fn request_scope(
    refs: &BTreeSet<&PullRequestRef>,
    groups: &BTreeMap<PullRequestRef, GroupKey>,
) -> ReviewRequestScope {
    let repositories: BTreeSet<_> = refs.iter().map(|pr| (pr.host(), pr.repository())).collect();
    if repositories.len() > 1 {
        return ReviewRequestScope::Repositories(repositories.len() as u32);
    }
    let first = *refs
        .first()
        .expect("a request batch has at least two pull requests");
    let repo = first.repository().clone();
    if let Some(key) = groups.get(first)
        && refs.iter().all(|pr| groups.get(*pr) == Some(key))
    {
        return ReviewRequestScope::Group(key.clone(), repo);
    }
    ReviewRequestScope::Repository(repo)
}

fn pull_request_notification(events: &[&ActivityEvent]) -> Notification {
    let first = events[0];
    let target = if events.len() == 1 {
        first.target().clone()
    } else {
        events
            .iter()
            .find(|event| {
                matches!(
                    event.kind(),
                    EventKind::Replied(_) | EventKind::ChangesRequested(_)
                )
            })
            .map_or_else(
                || pull_request_page(first.reference()),
                |event| event.target().clone(),
            )
    };

    activity_notification(events, target)
}

struct Line<'a> {
    actor: &'a Actor,
    action: Action,
    detail: ActivityDetail,
    weight: u8,
}

fn actor_line(event: &ActivityEvent) -> Option<Line<'_>> {
    use ActivityDetail::{CommentCount, MergeReadiness, Repository};
    let actor = event.actor()?;
    let (weight, action, detail) = match event.kind() {
        EventKind::ChangesRequested(n) => (0, Action::ChangesRequested, CommentCount(*n)),
        EventKind::Approved(readiness) => (1, Action::Approved, MergeReadiness(readiness.clone())),
        EventKind::Replied(n) => (2, Action::Replied, CommentCount(*n)),
        EventKind::ReviewRequested => (
            3,
            Action::ReviewRequested,
            Repository(event.reference().repository().clone()),
        ),
        EventKind::Merged(_)
        | EventKind::Closed
        | EventKind::BecameBlocked(..)
        | EventKind::BecameMergeable => return None,
    };
    Some(Line {
        actor,
        action,
        detail,
        weight,
    })
}

fn activity_notification(events: &[&ActivityEvent], target: OpenTarget) -> Notification {
    let mut lines: Vec<_> = events
        .iter()
        .filter_map(|event| actor_line(event))
        .collect();
    lines.sort_by_key(|line| line.weight);
    let mut seen = BTreeSet::new();
    let mut kept = lines
        .into_iter()
        .filter(|line| seen.insert(line.actor.login()));
    let Some(mut first) = kept.next() else {
        return state_notification(events, target);
    };
    let mut rest = Vec::new();
    for line in kept {
        rest.push((line.actor.clone(), line.action));
        if line.action == first.action
            && let (ActivityDetail::CommentCount(total), ActivityDetail::CommentCount(count)) =
                (&mut first.detail, line.detail)
        {
            *total += count;
        }
    }
    Notification::pull_request_activity(
        events[0].reference().clone(),
        events[0].title().to_owned(),
        (first.actor.clone(), first.action),
        rest,
        first.detail,
        target,
    )
}

fn state_notification(events: &[&ActivityEvent], target: OpenTarget) -> Notification {
    let first = events[0];
    let reference = first.reference().clone();
    let title = first.title().to_owned();
    let blocker = events
        .iter()
        .filter_map(|event| match event.kind() {
            EventKind::BecameBlocked(blocker, approval) => Some((blocker, *approval)),
            _ => None,
        })
        .min_by_key(|(blocker, _)| blocker.kind());
    if let Some((blocker, approval)) = blocker {
        Notification::became_blocked(reference, title, blocker.clone(), approval, target)
    } else {
        Notification::became_mergeable(reference, title, target)
    }
}

fn pull_request_page(pr: &PullRequestRef) -> OpenTarget {
    let repo = pr.repository();
    let url = format!(
        "https://{}/{}/{}/pull/{}",
        pr.host().as_str(),
        repo.owner(),
        repo.name(),
        pr.number()
    );
    OpenTarget::new(&url, pr.host()).expect("the pull request page uses its own host")
}
