use crate::messages::{
    MessageArg::{self, Number, Text},
    Messages,
};
// The tests in text/tests.rs import some activity types through `use super::*`.
// Production code here does not use them.
#[cfg(test)]
use pr_nudger_domain::activity::*;
use pr_nudger_domain::{
    attention::Action,
    identity::Actor,
    language::Locale,
    merge_readiness::{Blocker, MergeReadiness, WaitReason},
    notification::{ActivityDetail, Headline, NotificationContent, ReviewRequestScope},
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
    (
        headline_text(content.headline(), locale, messages),
        detail_text(content, locale, messages),
    )
}

fn headline_text(headline: Option<Headline<'_>>, locale: &Locale, messages: &Messages) -> String {
    let text = |key: &str, args: &[(&str, MessageArg)]| messages.text(locale, key, args);
    let sentence = |actor: &Actor, action: Action| {
        text(
            action_key(action),
            &[("actor", Text(actor.login().as_str()))],
        )
    };

    match headline {
        None => String::new(),
        Some(Headline::Acted { actor, action }) => sentence(actor, action),
        Some(Headline::TwoActed { first, second }) => text(
            "notification.two_actors",
            &[
                ("first", Text(&sentence(first.0, first.1))),
                ("second", Text(&sentence(second.0, second.1))),
            ],
        ),
        Some(Headline::ActedWithOthers { actor, others }) => text(
            "notification.others",
            &[
                ("actor", Text(actor.login().as_str())),
                ("count", Number(others as u64)),
            ],
        ),
        Some(Headline::BecameMergeable) => text("notification.became_mergeable", &[]),
        Some(Headline::ChecksFailed) => text("notification.checks_failed", &[]),
        Some(Headline::Conflicts) => text("notification.conflicts", &[]),
        Some(Headline::NoLongerMergeable) => text("notification.became_blocked", &[]),
        Some(Headline::MergedBy(actor)) => text(
            "notification.merged.by",
            &[("actor", Text(actor.login().as_str()))],
        ),
        Some(Headline::Merged) => text("notification.merged.unknown", &[]),
        Some(Headline::OtherAuthorMerged(author)) => text(
            "notification.merged.other",
            &[("author", Text(author.login().as_str()))],
        ),
        Some(Headline::ClosedBy(actor)) => text(
            "notification.closed.by",
            &[("actor", Text(actor.login().as_str()))],
        ),
        Some(Headline::Closed) => text("notification.closed.unknown", &[]),
        Some(Headline::MoreDepartures(count)) => text(
            "notification.more_departures",
            &[("count", Number(count.into()))],
        ),
        Some(Headline::AbsenceSummary(summary)) => text(
            "notification.absence_summary",
            &[("count", Number(summary.event_count().into()))],
        ),
        Some(Headline::UpdateAvailable(version)) => text(
            "notification.update_available",
            &[("version", Text(&version.to_string()))],
        ),
    }
}

fn action_key(action: Action) -> &'static str {
    match action {
        Action::ReviewRequested => "notification.review_requested",
        Action::Replied => "notification.replied",
        Action::ChangesRequested => "notification.changes_requested",
        Action::Approved => "notification.approved",
    }
}

fn detail_text(content: &NotificationContent, locale: &Locale, messages: &Messages) -> String {
    let text = |key: &str, args: &[(&str, MessageArg)]| messages.text(locale, key, args);
    let status = |title: &str, value: String| {
        text(
            "notification.status",
            &[("title", Text(title)), ("status", Text(&value))],
        )
    };

    match content {
        NotificationContent::Merged {
            reference, title, ..
        }
        | NotificationContent::Closed {
            reference, title, ..
        } => text(
            "notification.departure.detail",
            &[
                ("title", Text(title)),
                ("repository", Text(&reference.repository().full_name())),
                ("number", Number(reference.number().into())),
            ],
        ),
        NotificationContent::MoreDepartures(_) | NotificationContent::AbsenceSummary(_) => {
            text("notification.open_list", &[])
        }
        NotificationContent::PullRequestActivity { title, detail, .. } => match detail {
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
        },
        NotificationContent::BecameMergeable { title, .. } => title.clone(),
        NotificationContent::BecameBlocked { title, blocker, .. } => {
            status(title, blocker_text(blocker, locale, messages))
        }
        NotificationContent::ReviewRequests { count, scope, .. } => {
            let count = ("count", Number((*count).into()));
            match scope {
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
            }
        }
        NotificationContent::UpdateAvailable(_) => text("notification.open_download", &[]),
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
