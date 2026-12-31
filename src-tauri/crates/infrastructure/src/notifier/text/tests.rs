use super::*;
use grn_domain::{
    activity::AbsenceSummary,
    grouping::GroupKey,
    identity::{ActorKind, Host, Login, PullRequestRef, RepositoryName},
    merge_readiness::{Blockers, WaitReasons},
    open_target::OpenTarget,
    pull_request::{FailedCheck, FailedChecks},
};
use proptest::prelude::*;

#[track_caller]
fn check(content: NotificationContent, en: (&str, &str)) {
    let messages = Messages::load();
    let locale = Locale::new("en", &messages.shipped()).unwrap();
    assert_eq!(
        render(&content, &locale, &messages),
        (en.0.into(), en.1.into())
    );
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
fn update_available_in_english_and_japanese() {
    use grn_domain::{notification::Notification, update::AppVersion};

    let notice = Notification::update_available(AppVersion::parse("0.3.0").unwrap());
    check(
        notice.content().clone(),
        (
            "Version 0.3.0 is available",
            "Click to open the download page",
        ),
    );

    let messages = Messages::load();
    let locale = Locale::new("ja", &messages.shipped()).unwrap();
    let ja: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../locales/ja.json"
    )))
    .unwrap();
    assert_eq!(
        render(notice.content(), &locale, &messages),
        (
            ja["notification.update_available"]
                .as_str()
                .unwrap()
                .replace("{version}", "0.3.0"),
            ja["notification.open_download"]
                .as_str()
                .unwrap()
                .to_owned(),
        )
    );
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
    let checks = ["a", "b", "c", "d"];
    for (count, english) in [
        (3, "Fix · Checks failed: a, b, c"),
        (4, "Fix · Checks failed: a, b, c and 1 more"),
    ] {
        approval(
            "ken",
            "Fix",
            MergeReadiness::Blocked(Blockers::new(vec![failed(&checks[..count])]).unwrap()),
            ("ken approved", english),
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
    );
}

#[track_caller]
fn approval(login: &str, title: &str, value: MergeReadiness, english: (&str, &str)) {
    check(
        activity(
            title,
            &[(login, Action::Approved)],
            ActivityDetail::MergeReadiness(value),
        ),
        english,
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
    );
    approval(
        "sora",
        "Add audit log export",
        MergeReadiness::Blocked(Blockers::new(vec![failed(&["unit-test", "lint"])]).unwrap()),
        (
            "sora approved",
            "Add audit log export · Checks failed: unit-test, lint",
        ),
    );
    approval(
        "mika",
        "Tighten rate limit",
        MergeReadiness::Waiting(WaitReasons::new(vec![WaitReason::MoreApprovalsNeeded]).unwrap()),
        ("mika approved", "Tighten rate limit · Needs more approvals"),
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
    );
    check(
        NotificationContent::BecameBlocked {
            approval: ApprovalStatus::Approved,
            reference: reference(),
            title: "Rename billing module".into(),
            blocker: Blocker::Conflict,
        },
        ("No longer mergeable", "Rename billing module · Conflicts"),
    );
    for (blocker, lines) in [
        (Blocker::Conflict, ("Conflicts", "Fix · Conflicts")),
        (
            failed(&["lint"]),
            ("Checks failed", "Fix · Checks failed: lint"),
        ),
    ] {
        check(
            NotificationContent::BecameBlocked {
                approval: ApprovalStatus::BeforeApproval,
                reference: reference(),
                title: "Fix".into(),
                blocker,
            },
            lines,
        );
    }
    check(
        NotificationContent::AbsenceSummary(AbsenceSummary::new(6).unwrap()),
        ("6 updates while you were away", "Click to open the list"),
    );
}

#[test]
fn several_people() {
    let mut actions = vec![("mika", Action::ChangesRequested), ("ken", Action::Replied)];
    check(
        activity("Fix", &actions, ActivityDetail::CommentCount(1)),
        ("mika requested changes, ken replied", "Fix · 1 comment"),
    );
    actions.push(("sora", Action::Replied));
    check(
        activity("Fix", &actions, ActivityDetail::CommentCount(1)),
        ("mika and 2 others", "Fix · 1 comment"),
    );
}

#[test]
fn review_request_batches() {
    let batch = |count, scope| NotificationContent::ReviewRequests {
        actor: actor("sora"),
        count,
        scope,
    };
    check(
        batch(
            3,
            ReviewRequestScope::Group(GroupKey::new("PLA-482".into()).unwrap(), repo()),
        ),
        (
            "sora requested your review",
            "3 pull requests in PLA-482 · acme/platform",
        ),
    );
    check(
        batch(4, ReviewRequestScope::Repository(repo())),
        (
            "sora requested your review",
            "4 pull requests · acme/platform",
        ),
    );
    check(
        batch(4, ReviewRequestScope::Repositories(2)),
        (
            "sora requested your review",
            "4 pull requests in 2 repositories",
        ),
    );
}

#[test]
fn all_status_details_in_order() {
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
    );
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
    );
    approval(
        "ken",
        "Fix",
        MergeReadiness::Waiting(
            WaitReasons::new(vec![WaitReason::ChecksRunning, WaitReason::Draft]).unwrap(),
        ),
        ("ken approved", "Fix · Checks running · Draft"),
    );
    for (reason, line) in [
        (WaitReason::Computing, "Fix · Checking merge readiness"),
        (WaitReason::Unknown, "Fix · GitHub is blocking the merge"),
    ] {
        approval(
            "ken",
            "Fix",
            MergeReadiness::Waiting(WaitReasons::new(vec![reason]).unwrap()),
            ("ken approved", line),
        );
    }
}

const NAME: &str = "[aB1é日-]{1,8}";
const COUNT: std::ops::RangeInclusive<u32> = 1..=1_000;

fn repository_name() -> impl Strategy<Value = RepositoryName> {
    (NAME, NAME).prop_map(|(owner, name)| RepositoryName::new(owner, name).unwrap())
}

fn pull_request() -> impl Strategy<Value = PullRequestRef> {
    repository_name()
        .prop_map(|repo| PullRequestRef::new(Host::new("github.com").unwrap(), repo, 1).unwrap())
}

fn blocker() -> impl Strategy<Value = Blocker> {
    prop_oneof![
        Just(Blocker::Conflict),
        Just(Blocker::BehindBase),
        prop::collection::vec(NAME, 1..=5)
            .prop_map(|names| { failed(&names.iter().map(String::as_str).collect::<Vec<_>>()) }),
    ]
}

fn merge_readiness() -> impl Strategy<Value = MergeReadiness> {
    let reason = prop_oneof![
        Just(WaitReason::MoreApprovalsNeeded),
        Just(WaitReason::ChecksRunning),
        Just(WaitReason::Draft),
        Just(WaitReason::Computing),
        Just(WaitReason::Unknown),
    ];
    prop_oneof![
        any::<bool>().prop_map(|non_required_check_failed| MergeReadiness::Ready {
            non_required_check_failed,
        }),
        prop::collection::vec(blocker(), 1..=3)
            .prop_map(|items| MergeReadiness::Blocked(Blockers::new(items).unwrap())),
        prop::collection::vec(reason, 1..=5)
            .prop_map(|items| MergeReadiness::Waiting(WaitReasons::new(items).unwrap())),
    ]
}

fn content() -> impl Strategy<Value = NotificationContent> {
    let person = || NAME.prop_map(|login| actor(&login));
    let action = prop_oneof![
        Just(Action::ReviewRequested),
        Just(Action::Replied),
        Just(Action::ChangesRequested),
        Just(Action::Approved),
    ];
    let actions = prop::collection::vec((person(), action), 1..=4);
    let detail = prop_oneof![
        repository_name().prop_map(ActivityDetail::Repository),
        COUNT.prop_map(ActivityDetail::CommentCount),
        merge_readiness().prop_map(ActivityDetail::MergeReadiness),
    ];
    let scope = prop_oneof![
        (NAME, repository_name()).prop_map(|(name, repo)| {
            ReviewRequestScope::Group(GroupKey::new(name).unwrap(), repo)
        }),
        repository_name().prop_map(ReviewRequestScope::Repository),
        COUNT.prop_map(ReviewRequestScope::Repositories),
    ];
    prop_oneof![
        (pull_request(), NAME, actions, detail).prop_map(|(reference, title, actions, detail)| {
            NotificationContent::PullRequestActivity {
                reference,
                title,
                actions,
                detail,
            }
        }),
        (pull_request(), NAME).prop_map(|(reference, title)| {
            NotificationContent::BecameMergeable { reference, title }
        }),
        (pull_request(), NAME, blocker()).prop_map(|(reference, title, blocker)| {
            NotificationContent::BecameBlocked {
                approval: ApprovalStatus::Approved,
                reference,
                title,
                blocker,
            }
        }),
        (person(), COUNT, scope).prop_map(|(actor, count, scope)| {
            NotificationContent::ReviewRequests {
                actor,
                count,
                scope,
            }
        }),
        (
            pull_request(),
            NAME,
            prop::option::of(person()),
            prop_oneof![Just(Ownership::Viewer), person().prop_map(Ownership::Other),]
        )
            .prop_map(
                |(reference, title, by, ownership)| NotificationContent::Merged {
                    reference,
                    title,
                    by,
                    ownership,
                }
            ),
        (pull_request(), NAME, prop::option::of(person())).prop_map(|(reference, title, by)| {
            NotificationContent::Closed {
                reference,
                title,
                by,
            }
        }),
        COUNT.prop_map(NotificationContent::MoreDepartures),
        COUNT.prop_map(|count| NotificationContent::AbsenceSummary(
            AbsenceSummary::new(count).unwrap()
        )),
    ]
}

proptest! {
    #![proptest_config(crate::proptest_config::config(256))]

    #[test]
    fn every_shipped_language_fills_both_lines(content in content()) {
        let messages = Messages::load();
        let shipped = messages.shipped();
        for tag in shipped.tags() {
            let locale = Locale::new(tag, &shipped).unwrap();
            let (first, second) = render(&content, &locale, &messages);
            prop_assert!(!first.is_empty(), "{} has an empty first line", tag);
            for line in [first, second] {
                prop_assert!(!line.contains(['{', '}']), "{}: {}", tag, line);
            }
        }
    }
}

#[test]
fn departures_name_the_person_or_the_other_author() {
    let title = "Bump retry default to 3";
    let detail = "Bump retry default to 3 · acme/api #1398";
    let reference = PullRequestRef::new(
        Host::new("github.com").unwrap(),
        RepositoryName::new("acme".into(), "api".into()).unwrap(),
        1398,
    )
    .unwrap();
    let merged = |ownership, by| NotificationContent::Merged {
        reference: reference.clone(),
        title: title.into(),
        ownership,
        by,
    };
    let closed = |by| NotificationContent::Closed {
        reference: reference.clone(),
        title: title.into(),
        by,
    };
    check(
        merged(Ownership::Viewer, Some(actor("mika"))),
        ("mika merged your pull request", detail),
    );
    check(
        merged(Ownership::Other(actor("ken")), Some(actor("mika"))),
        ("ken's pull request was merged", detail),
    );
    check(
        closed(Some(actor("ken"))),
        ("ken closed your pull request", detail),
    );
    for by in [
        None,
        Some(Actor::new(
            Login::new("auto[bot]").unwrap(),
            ActorKind::Bot,
            String::new(),
        )),
    ] {
        check(
            merged(Ownership::Viewer, by.clone()),
            ("Your pull request was merged", detail),
        );
        check(closed(by), ("Your pull request was closed", detail));
    }
}

#[test]
fn more_departures_uses_singular_and_plural_forms() {
    for (n, line) in [
        (1, "1 more pull request was merged or closed"),
        (3, "3 more pull requests were merged or closed"),
    ] {
        check(
            NotificationContent::MoreDepartures(n),
            (line, "Click to open the list"),
        );
    }
}
