use crate::{
    activity::{AbsenceSummary, ActivityEvent, EventKind},
    attention::Action,
    grouping::GroupKey,
    identity::{Actor, PullRequestRef, RepositoryName},
    merge_readiness::{Blocker, MergeReadiness},
    open_target::OpenTarget,
    settings::MutedRepositories,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notification {
    content: NotificationContent,
    icon: NotificationIcon,
    target: NotificationTarget,
}

impl Notification {
    pub fn new(
        content: NotificationContent,
        icon: NotificationIcon,
        target: NotificationTarget,
    ) -> Self {
        Self {
            content,
            icon,
            target,
        }
    }

    pub fn content(&self) -> &NotificationContent {
        &self.content
    }

    pub fn icon(&self) -> NotificationIcon {
        self.icon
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
    },
    ReviewRequests {
        actor: Actor,
        count: u32,
        scope: ReviewRequestScope,
    },
    AbsenceSummary(AbsenceSummary),
}

pub fn batch(
    events: &[ActivityEvent],
    summary: Option<&AbsenceSummary>,
    muted: &MutedRepositories,
    groups: &BTreeMap<PullRequestRef, GroupKey>,
) -> Vec<Notification> {
    if let Some(summary) = summary {
        return vec![Notification::new(
            NotificationContent::AbsenceSummary(summary.clone()),
            NotificationIcon::PullRequest,
            NotificationTarget::Panel,
        )];
    }

    let mut visible: Vec<_> = events
        .iter()
        .filter(|event| {
            let pr = event.reference();
            !muted
                .repositories()
                .contains(&(pr.host().clone(), pr.repository().clone()))
                && (event.actor().is_some()
                    || matches!(
                        event.kind(),
                        EventKind::BecameMergeable | EventKind::BecameBlocked(_)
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
        let content = NotificationContent::ReviewRequests {
            actor: actor.clone(),
            count: refs.len() as u32,
            scope: request_scope(refs, groups),
        };
        result.push((
            index,
            Notification::new(
                content,
                NotificationIcon::PullRequest,
                NotificationTarget::Panel,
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

    let (content, icon) = activity_content(events).unwrap_or_else(|| state_content(events));
    Notification::new(content, icon, NotificationTarget::Open(target))
}

struct Line<'a> {
    actor: &'a Actor,
    action: Action,
    detail: ActivityDetail,
    icon: NotificationIcon,
    weight: u8,
}

fn actor_line(event: &ActivityEvent) -> Option<Line<'_>> {
    use ActivityDetail::{CommentCount, MergeReadiness, Repository};
    let actor = event.actor()?;
    let (weight, action, detail, icon) = match event.kind() {
        EventKind::ChangesRequested(n) => (
            0,
            Action::ChangesRequested,
            CommentCount(*n),
            NotificationIcon::PullRequest,
        ),
        EventKind::Approved(readiness) => (
            1,
            Action::Approved,
            MergeReadiness(readiness.clone()),
            NotificationIcon::Approved,
        ),
        EventKind::Replied(n) => (
            2,
            Action::Replied,
            CommentCount(*n),
            NotificationIcon::Reply,
        ),
        EventKind::ReviewRequested => (
            3,
            Action::ReviewRequested,
            Repository(event.reference().repository().clone()),
            NotificationIcon::PullRequest,
        ),
        EventKind::BecameBlocked(_) | EventKind::BecameMergeable => return None,
    };
    Some(Line {
        actor,
        action,
        detail,
        icon,
        weight,
    })
}

fn activity_content(events: &[&ActivityEvent]) -> Option<(NotificationContent, NotificationIcon)> {
    let mut lines: Vec<_> = events
        .iter()
        .filter_map(|event| actor_line(event))
        .collect();
    lines.sort_by_key(|line| line.weight);
    let mut seen = BTreeSet::new();
    let mut kept = lines
        .into_iter()
        .filter(|line| seen.insert(line.actor.login()));
    let mut first = kept.next()?;
    let mut actions = vec![(first.actor.clone(), first.action)];
    for line in kept {
        actions.push((line.actor.clone(), line.action));
        if line.action == first.action
            && let (ActivityDetail::CommentCount(total), ActivityDetail::CommentCount(count)) =
                (&mut first.detail, line.detail)
        {
            *total += count;
        }
    }
    let content = NotificationContent::PullRequestActivity {
        reference: events[0].reference().clone(),
        title: events[0].title().to_owned(),
        actions,
        detail: first.detail,
    };
    Some((content, first.icon))
}

fn state_content(events: &[&ActivityEvent]) -> (NotificationContent, NotificationIcon) {
    let first = events[0];
    let reference = first.reference().clone();
    let title = first.title().to_owned();
    let blocker = events
        .iter()
        .filter_map(|event| match event.kind() {
            EventKind::BecameBlocked(blocker) => Some(blocker),
            _ => None,
        })
        .min_by_key(|blocker| match blocker {
            Blocker::Conflict => 0,
            Blocker::FailedChecks(_) => 1,
            Blocker::BehindBase => 2,
        });
    if let Some(blocker) = blocker {
        (
            NotificationContent::BecameBlocked {
                reference,
                title,
                blocker: blocker.clone(),
            },
            NotificationIcon::PullRequest,
        )
    } else {
        (
            NotificationContent::BecameMergeable { reference, title },
            NotificationIcon::Mergeable,
        )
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
