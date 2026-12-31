use crate::{
    activity::{AbsenceSummary, ActivityEvent, ApprovalStatus, EventKind},
    attention::{Action, MutedRepositories},
    grouping::GroupKey,
    identity::{Actor, PullRequestRef, RepositoryName},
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
                approved: approval == ApprovalStatus::Approved,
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
            NotificationContent::BecameMergeable { .. } => NotificationIcon::Mergeable,
            NotificationContent::BecameBlocked { .. }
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
        approved: bool,
    },
    ReviewRequests {
        actor: Actor,
        count: u32,
        scope: ReviewRequestScope,
    },
    AbsenceSummary(AbsenceSummary),
    UpdateAvailable(AppVersion),
}

pub fn batch(
    events: &[ActivityEvent],
    summary: Option<&AbsenceSummary>,
    muted: &MutedRepositories,
    groups: &BTreeMap<PullRequestRef, GroupKey>,
) -> Vec<Notification> {
    if let Some(summary) = summary {
        return vec![Notification::absence_summary(summary.clone())];
    }

    let mut visible: Vec<_> = events
        .iter()
        .filter(|event| {
            !muted.contains(event.reference())
                && (event.actor().is_some()
                    || matches!(
                        event.kind(),
                        EventKind::BecameMergeable | EventKind::BecameBlocked(..)
                    ))
        })
        .collect();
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
        EventKind::BecameBlocked(..) | EventKind::BecameMergeable => return None,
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
        .min_by_key(|(blocker, _)| blocker.rank());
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
