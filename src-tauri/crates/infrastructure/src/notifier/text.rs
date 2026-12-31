use crate::messages::{
    MessageArg::{self, Number, Text},
    Messages,
};
use grn_domain::{
    activity::{ApprovalStatus, Ownership},
    attention::Action,
    identity::{Actor, ActorKind, PullRequestRef},
    language::Locale,
    merge_readiness::{Blocker, MergeReadiness, WaitReason},
    notification::{ActivityDetail, NotificationContent, ReviewRequestScope},
};

#[cfg(any(all(unix, not(target_os = "macos")), test))]
pub fn escape_markup(body: &str) -> String {
    body.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub fn render(
    content: &NotificationContent,
    locale: &Locale,
    messages: &Messages,
) -> (String, String) {
    let text = |key: &str, args: &[(&str, MessageArg)]| messages.text(locale, key, args);
    let sentence = |actor: &Actor, action: &Action| {
        let key = match action {
            Action::ReviewRequested => "notification.review_requested",
            Action::Replied => "notification.replied",
            Action::ChangesRequested => "notification.changes_requested",
            Action::Approved => "notification.approved",
        };
        text(key, &[("actor", Text(actor.login().as_str()))])
    };
    let status = |title: &str, value: String| {
        text(
            "notification.status",
            &[("title", Text(title)), ("status", Text(&value))],
        )
    };

    let departure_detail = |reference: &PullRequestRef, title: &str| {
        text(
            "notification.departure.detail",
            &[
                ("title", Text(title)),
                ("repository", Text(&reference.repository().full_name())),
                ("number", Number(reference.number().into())),
            ],
        )
    };
    let own_departure = |by: &Option<Actor>, named: &str, unnamed: &str| match by {
        Some(actor) if actor.kind() == ActorKind::Human => {
            text(named, &[("actor", Text(actor.login().as_str()))])
        }
        _ => text(unnamed, &[]),
    };

    match content {
        NotificationContent::Merged {
            reference,
            title,
            by,
            ownership,
        } => (
            match ownership {
                Ownership::Viewer => {
                    own_departure(by, "notification.merged.by", "notification.merged.unknown")
                }
                Ownership::Other(author) => text(
                    "notification.merged.other",
                    &[("author", Text(author.login().as_str()))],
                ),
            },
            departure_detail(reference, title),
        ),
        NotificationContent::Closed {
            reference,
            title,
            by,
        } => (
            own_departure(by, "notification.closed.by", "notification.closed.unknown"),
            departure_detail(reference, title),
        ),
        NotificationContent::MoreDepartures(count) => (
            text(
                "notification.more_departures",
                &[("count", Number((*count).into()))],
            ),
            text("notification.open_list", &[]),
        ),
        NotificationContent::PullRequestActivity {
            title,
            actions,
            detail,
            ..
        } => {
            let first = match actions.as_slice() {
                [] => String::new(),
                [(actor, action)] => sentence(actor, action),
                [(a, first), (b, second)] => text(
                    "notification.two_actors",
                    &[
                        ("first", Text(&sentence(a, first))),
                        ("second", Text(&sentence(b, second))),
                    ],
                ),
                [(actor, _), others @ ..] => text(
                    "notification.others",
                    &[
                        ("actor", Text(actor.login().as_str())),
                        ("count", Number(others.len() as u64)),
                    ],
                ),
            };
            let second = match detail {
                ActivityDetail::Repository(repo) => text(
                    "notification.review_request.single",
                    &[
                        ("title", Text(title)),
                        ("repository", Text(&repo.full_name())),
                    ],
                ),
                ActivityDetail::CommentCount(count) => text(
                    "notification.comments",
                    &[("title", Text(title)), ("count", Number((*count).into()))],
                ),
                ActivityDetail::MergeReadiness(value) => {
                    status(title, readiness(value, locale, messages))
                }
            };
            (first, second)
        }
        NotificationContent::BecameMergeable { title, .. } => {
            (text("notification.became_mergeable", &[]), title.clone())
        }
        NotificationContent::BecameBlocked {
            title,
            blocker,
            approval,
            ..
        } => (
            text(
                match (approval, blocker) {
                    (ApprovalStatus::BeforeApproval, Blocker::FailedChecks(_)) => {
                        "notification.checks_failed"
                    }
                    (ApprovalStatus::BeforeApproval, Blocker::Conflict) => "notification.conflicts",
                    _ => "notification.became_blocked",
                },
                &[],
            ),
            status(title, blocker_text(blocker, locale, messages)),
        ),
        NotificationContent::ReviewRequests {
            actor,
            count,
            scope,
        } => {
            let count = ("count", Number((*count).into()));
            let second = match scope {
                ReviewRequestScope::Group(group, repo) => text(
                    "notification.review_request.group",
                    &[
                        count,
                        ("group", Text(group.name())),
                        ("repository", Text(&repo.full_name())),
                    ],
                ),
                ReviewRequestScope::Repository(repo) => text(
                    "notification.review_request.repository",
                    &[count, ("repository", Text(&repo.full_name()))],
                ),
                ReviewRequestScope::Repositories(n) => text(
                    "notification.review_request.repositories",
                    &[count, ("repositories", Number((*n).into()))],
                ),
            };
            (sentence(actor, &Action::ReviewRequested), second)
        }
        NotificationContent::UpdateAvailable(version) => (
            text(
                "notification.update_available",
                &[("version", Text(&version.to_string()))],
            ),
            text("notification.open_download", &[]),
        ),
        NotificationContent::AbsenceSummary(summary) => (
            text(
                "notification.absence_summary",
                &[("count", Number(summary.event_count().into()))],
            ),
            text("notification.open_list", &[]),
        ),
    }
}

fn readiness(value: &MergeReadiness, locale: &Locale, messages: &Messages) -> String {
    let join = |first: String, next: String| {
        messages.text(
            locale,
            "status.join",
            &[("first", Text(&first)), ("next", Text(&next))],
        )
    };
    match value {
        MergeReadiness::Ready {
            non_required_check_failed,
        } => {
            let ready = messages.text(locale, "status.ready", &[]);
            if *non_required_check_failed {
                join(
                    ready,
                    messages.text(locale, "status.non_required_check_failed", &[]),
                )
            } else {
                ready
            }
        }
        MergeReadiness::Blocked(blockers) => blockers
            .items()
            .iter()
            .map(|b| blocker_text(b, locale, messages))
            .reduce(join)
            .unwrap_or_default(),
        MergeReadiness::Waiting(reasons) => reasons
            .items()
            .iter()
            .map(|reason| {
                let key = match reason {
                    WaitReason::MoreApprovalsNeeded => "status.wait.more_approvals_needed",
                    WaitReason::ChecksRunning => "status.wait.checks_running",
                    WaitReason::Draft => "status.wait.draft",
                    WaitReason::Computing => "status.wait.computing",
                    WaitReason::Unknown => "status.wait.unknown",
                };
                messages.text(locale, key, &[])
            })
            .reduce(join)
            .unwrap_or_default(),
    }
}

fn blocker_text(blocker: &Blocker, locale: &Locale, messages: &Messages) -> String {
    match blocker {
        Blocker::Conflict => messages.text(locale, "status.blocker.conflict", &[]),
        Blocker::BehindBase => messages.text(locale, "status.blocker.behind_base", &[]),
        Blocker::FailedChecks(checks) => {
            let (named, more) = checks.listed();
            let mut names = named
                .iter()
                .map(|check| check.name().to_owned())
                .reduce(|first, next| {
                    messages.text(
                        locale,
                        "status.check_names",
                        &[("first", Text(&first)), ("next", Text(&next))],
                    )
                })
                .unwrap_or_default();
            if more > 0 {
                names = messages.text(
                    locale,
                    "status.more_checks",
                    &[("names", Text(&names)), ("count", Number(u64::from(more)))],
                );
            }
            messages.text(
                locale,
                "status.blocker.failed_checks",
                &[("names", Text(&names))],
            )
        }
    }
}

#[cfg(test)]
mod tests;
