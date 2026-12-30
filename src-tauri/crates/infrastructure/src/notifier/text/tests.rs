use super::*;
use grn_domain::{
    activity::AbsenceSummary,
    grouping::GroupKey,
    identity::{ActorKind, Host, Login, PullRequestRef, RepositoryName},
    merge_readiness::{Blockers, FailedCheck, FailedChecks, WaitReasons},
    notification::{NotificationIcon, NotificationTarget},
    open_target::OpenTarget,
};
use serde_json::Value;
use std::{fs, sync::LazyLock};

fn ja(key: &str, args: &[(&str, &str)]) -> String {
    static CATALOG: LazyLock<Value> = LazyLock::new(|| {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../locales/ja.json");
        serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
    });
    let message = &CATALOG[key];
    let template = message
        .as_str()
        .unwrap_or_else(|| message["other"].as_str().unwrap());
    args.iter().fold(template.to_owned(), |s, (name, value)| {
        s.replace(&format!("{{{name}}}"), value)
    })
}

#[track_caller]
fn check(content: NotificationContent, en: (&str, &str), japanese: (String, String)) {
    let notification = Notification::new(
        content,
        NotificationIcon::PullRequest,
        NotificationTarget::Panel,
    );
    let messages = Messages::load();
    let lines = |tag| {
        render(
            &notification,
            &Locale::new(tag, &messages.shipped()).unwrap(),
            &messages,
        )
    };
    assert_eq!(lines("en"), (en.0.into(), en.1.into()));
    assert_eq!(lines("ja"), japanese);
}

fn repo() -> RepositoryName {
    RepositoryName::new("acme".into(), "platform".into()).unwrap()
}

fn reference() -> PullRequestRef {
    PullRequestRef::new(Host::new("github.com").unwrap(), repo(), 1).unwrap()
}

fn actor(login: &str) -> Actor {
    Actor::new(Login::new(login).unwrap(), ActorKind::Human, String::new())
}

fn activity(
    title: &str,
    actions: &[(&str, Action)],
    detail: ActivityDetail,
) -> NotificationContent {
    NotificationContent::PullRequestActivity {
        reference: reference(),
        title: title.into(),
        actions: actions
            .iter()
            .map(|(login, action)| (actor(login), *action))
            .collect(),
        detail,
    }
}

fn failed(names: &[&str]) -> Blocker {
    let target = OpenTarget::new(
        "https://github.com/acme/platform/checks",
        reference().host(),
    )
    .unwrap();
    Blocker::FailedChecks(
        FailedChecks::new(
            names
                .iter()
                .map(|name| FailedCheck::new((*name).into(), target.clone()).unwrap())
                .collect(),
        )
        .unwrap(),
    )
}

#[test]
fn escapes_markup_in_a_title() {
    let title = r#"Fix <a href="x"> & links"#;
    assert_eq!(
        escape_markup(title),
        r#"Fix &lt;a href="x"&gt; &amp; links"#
    );
}

#[test]
fn failed_check_name_limit() {
    let names = ja("status.check_names", &[("first", "a"), ("next", "b")]);
    let names = ja("status.check_names", &[("first", &names), ("next", "c")]);
    let more = ja("status.more_checks", &[("names", &names), ("count", "1")]);
    let checks = ["a", "b", "c", "d"];
    for (count, english, japanese) in [
        (3, "Fix · Checks failed: a, b, c", names),
        (4, "Fix · Checks failed: a, b, c and 1 more", more),
    ] {
        approval(
            "ken",
            "Fix",
            MergeReadiness::Blocked(Blockers::new(vec![failed(&checks[..count])]).unwrap()),
            ("ken approved", english),
            ja("status.blocker.failed_checks", &[("names", &japanese)]),
        );
    }
}

#[test]
fn review_requested() {
    let title = "Extract backoff helper";
    check(
        activity(
            title,
            &[("sora", Action::ReviewRequested)],
            ActivityDetail::Repository(repo()),
        ),
        (
            "sora requested your review",
            "Extract backoff helper · acme/platform",
        ),
        (
            ja("notification.review_requested", &[("actor", "sora")]),
            ja(
                "notification.review_request.single",
                &[("title", title), ("repository", "acme/platform")],
            ),
        ),
    );
}

#[test]
fn replies_and_change_requests() {
    let title = "Fix token refresh race";
    check(
        activity(
            title,
            &[("ken", Action::Replied)],
            ActivityDetail::CommentCount(2),
        ),
        ("ken replied", "Fix token refresh race · 2 comments"),
        (
            ja("notification.replied", &[("actor", "ken")]),
            ja("notification.comments", &[("title", title), ("count", "2")]),
        ),
    );
    check(
        activity(
            title,
            &[("mika", Action::ChangesRequested)],
            ActivityDetail::CommentCount(8),
        ),
        (
            "mika requested changes",
            "Fix token refresh race · 8 comments",
        ),
        (
            ja("notification.changes_requested", &[("actor", "mika")]),
            ja("notification.comments", &[("title", title), ("count", "8")]),
        ),
    );
}

#[track_caller]
fn approval(
    login: &str,
    title: &str,
    value: MergeReadiness,
    english: (&str, &str),
    status: String,
) {
    check(
        activity(
            title,
            &[(login, Action::Approved)],
            ActivityDetail::MergeReadiness(value),
        ),
        english,
        (
            ja("notification.approved", &[("actor", login)]),
            ja(
                "notification.status",
                &[("title", title), ("status", &status)],
            ),
        ),
    );
}

#[test]
fn approvals() {
    approval(
        "mika",
        "Bump retry default to 3",
        MergeReadiness::Ready {
            non_required_check_failed: false,
        },
        ("mika approved", "Bump retry default to 3 · Ready to merge"),
        ja("status.ready", &[]),
    );
    let names = ja(
        "status.check_names",
        &[("first", "unit-test"), ("next", "lint")],
    );
    approval(
        "sora",
        "Add audit log export",
        MergeReadiness::Blocked(Blockers::new(vec![failed(&["unit-test", "lint"])]).unwrap()),
        (
            "sora approved",
            "Add audit log export · Checks failed: unit-test, lint",
        ),
        ja("status.blocker.failed_checks", &[("names", &names)]),
    );
    approval(
        "mika",
        "Tighten rate limit",
        MergeReadiness::Waiting(WaitReasons::new(vec![WaitReason::MoreApprovalsNeeded]).unwrap()),
        ("mika approved", "Tighten rate limit · Needs more approvals"),
        ja("status.wait.more_approvals_needed", &[]),
    );
}

#[test]
fn readiness_changes_and_absence_summary() {
    check(
        NotificationContent::BecameMergeable {
            reference: reference(),
            title: "Add audit log export".into(),
        },
        ("Ready to merge", "Add audit log export"),
        (
            ja("notification.became_mergeable", &[]),
            "Add audit log export".into(),
        ),
    );
    check(
        NotificationContent::BecameBlocked {
            reference: reference(),
            title: "Rename billing module".into(),
            blocker: Blocker::Conflict,
        },
        ("No longer mergeable", "Rename billing module · Conflicts"),
        (
            ja("notification.became_blocked", &[]),
            ja(
                "notification.status",
                &[
                    ("title", "Rename billing module"),
                    ("status", &ja("status.blocker.conflict", &[])),
                ],
            ),
        ),
    );
    check(
        NotificationContent::AbsenceSummary(AbsenceSummary::new(6).unwrap()),
        ("6 updates while you were away", "Click to open the list"),
        (
            ja("notification.absence_summary", &[("count", "6")]),
            ja("notification.open_list", &[]),
        ),
    );
}

#[test]
fn several_people() {
    let mut actions = vec![("mika", Action::ChangesRequested), ("ken", Action::Replied)];
    let comments = ja("notification.comments", &[("title", "Fix"), ("count", "1")]);
    check(
        activity("Fix", &actions, ActivityDetail::CommentCount(1)),
        ("mika requested changes, ken replied", "Fix · 1 comment"),
        (
            ja(
                "notification.two_actors",
                &[
                    (
                        "first",
                        &ja("notification.changes_requested", &[("actor", "mika")]),
                    ),
                    ("second", &ja("notification.replied", &[("actor", "ken")])),
                ],
            ),
            comments.clone(),
        ),
    );
    actions.push(("sora", Action::Replied));
    check(
        activity("Fix", &actions, ActivityDetail::CommentCount(1)),
        ("mika and 2 others", "Fix · 1 comment"),
        (
            ja("notification.others", &[("actor", "mika"), ("count", "2")]),
            comments,
        ),
    );
}

#[test]
fn review_request_batches() {
    let batch = |count, scope| NotificationContent::ReviewRequests {
        actor: actor("sora"),
        count,
        scope,
    };
    let first = ja("notification.review_requested", &[("actor", "sora")]);
    check(
        batch(
            3,
            ReviewRequestScope::Group(GroupKey::new("PLA-482".into()).unwrap(), repo()),
        ),
        (
            "sora requested your review",
            "3 pull requests in PLA-482 · acme/platform",
        ),
        (
            first.clone(),
            ja(
                "notification.review_request.group",
                &[
                    ("count", "3"),
                    ("group", "PLA-482"),
                    ("repository", "acme/platform"),
                ],
            ),
        ),
    );
    check(
        batch(4, ReviewRequestScope::Repository(repo())),
        (
            "sora requested your review",
            "4 pull requests · acme/platform",
        ),
        (
            first.clone(),
            ja(
                "notification.review_request.repository",
                &[("count", "4"), ("repository", "acme/platform")],
            ),
        ),
    );
    check(
        batch(4, ReviewRequestScope::Repositories(2)),
        (
            "sora requested your review",
            "4 pull requests in 2 repositories",
        ),
        (
            first,
            ja(
                "notification.review_request.repositories",
                &[("count", "4"), ("repositories", "2")],
            ),
        ),
    );
}

#[test]
fn all_status_details_in_order() {
    let join = |first: &str, next: &str| ja("status.join", &[("first", first), ("next", next)]);
    approval(
        "ken",
        "Fix",
        MergeReadiness::Ready {
            non_required_check_failed: true,
        },
        (
            "ken approved",
            "Fix · Ready to merge · a non-required check failed",
        ),
        join(
            &ja("status.ready", &[]),
            &ja("status.non_required_check_failed", &[]),
        ),
    );
    let names = ja("status.check_names", &[("first", "a"), ("next", "b")]);
    let names = ja("status.check_names", &[("first", &names), ("next", "c")]);
    let names = ja("status.more_checks", &[("names", &names), ("count", "2")]);
    let checks = ja("status.blocker.failed_checks", &[("names", &names)]);
    approval(
        "ken",
        "Fix",
        MergeReadiness::Blocked(
            Blockers::new(vec![
                Blocker::Conflict,
                failed(&["a", "b", "c", "d", "e"]),
                Blocker::BehindBase,
            ])
            .unwrap(),
        ),
        (
            "ken approved",
            "Fix · Conflicts · Checks failed: a, b, c and 2 more · Branch out of date",
        ),
        join(
            &join(&ja("status.blocker.conflict", &[]), &checks),
            &ja("status.blocker.behind_base", &[]),
        ),
    );
    approval(
        "ken",
        "Fix",
        MergeReadiness::Waiting(
            WaitReasons::new(vec![WaitReason::ChecksRunning, WaitReason::Draft]).unwrap(),
        ),
        ("ken approved", "Fix · Checks running · Draft"),
        join(
            &ja("status.wait.checks_running", &[]),
            &ja("status.wait.draft", &[]),
        ),
    );
    for (reason, line, key) in [
        (
            WaitReason::Computing,
            "Fix · Checking merge readiness",
            "status.wait.computing",
        ),
        (
            WaitReason::Unknown,
            "Fix · GitHub is blocking the merge",
            "status.wait.unknown",
        ),
    ] {
        approval(
            "ken",
            "Fix",
            MergeReadiness::Waiting(WaitReasons::new(vec![reason]).unwrap()),
            ("ken approved", line),
            ja(key, &[]),
        );
    }
}
