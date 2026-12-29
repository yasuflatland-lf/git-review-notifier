use grn_domain::{
    activity::{AbsenceSummary, ActivityEvent, EventKind::*},
    attention::Action,
    grouping::GroupKey,
    identity::*,
    merge_readiness::*,
    notification::{
        ActivityDetail::{CommentCount, MergeReadiness as Readiness, Repository},
        Notification, NotificationContent as Content, NotificationIcon as Icon,
        NotificationTarget::*,
        ReviewRequestScope as Scope, batch,
    },
    open_target::OpenTarget,
    settings::MutedRepositories,
    time::Timestamp,
};
use std::collections::BTreeMap;

fn reference(repo: &str, number: u32) -> PullRequestRef {
    PullRequestRef::new(
        Host::new("github.com").unwrap(),
        RepositoryName::new("acme".into(), repo.into()).unwrap(),
        number,
    )
    .unwrap()
}

fn actor(login: &str) -> Actor {
    Actor::new(Login::new(login).unwrap(), ActorKind::Human, String::new())
}

fn target(path: &str) -> OpenTarget {
    OpenTarget::new(
        &format!("https://github.com/acme/{path}"),
        &Host::new("github.com").unwrap(),
    )
    .unwrap()
}

#[test]
fn batches_one_sync() {
    let first = reference("platform", 1);
    let second = reference("platform", 2);
    let third = reference("platform", 3);
    let other = reference("tools", 1);
    let repo = first.repository().clone();
    let key = GroupKey::new("PLA-482".into()).unwrap();
    let groups = BTreeMap::from([
        (first.clone(), key.clone()),
        (second.clone(), key.clone()),
        (other.clone(), key.clone()),
    ]);
    let muted = MutedRepositories::new(vec![(
        first.host().clone(),
        reference("quiet", 1).repository().clone(),
    )])
    .unwrap();
    let page = target("platform/pull/1");
    let comment = target("platform/pull/1#issuecomment-2");
    let review = target("platform/pull/1#pullrequestreview-3");
    let check = target("platform/actions/runs/4");
    let failed = Blocker::FailedChecks(
        FailedChecks::new(vec![
            FailedCheck::new("lint".into(), check.clone()).unwrap(),
        ])
        .unwrap(),
    );
    let ready = MergeReadiness::Ready {
        non_required_check_failed: false,
    };
    let blocked = MergeReadiness::Blocked(Blockers::new(vec![failed.clone()]).unwrap());
    let waiting =
        MergeReadiness::Waiting(WaitReasons::new(vec![WaitReason::MoreApprovalsNeeded]).unwrap());
    let summary = AbsenceSummary::new(6).unwrap();
    let event = |kind, who: Option<&str>, dest: &OpenTarget, time| {
        ActivityEvent::new(
            kind,
            first.clone(),
            "Fix".into(),
            who.map(actor),
            dest.clone(),
            Timestamp::new(time),
        )
    };
    let request = |pr: &PullRequestRef, time| {
        ActivityEvent::new(
            ReviewRequested,
            pr.clone(),
            "Fix".into(),
            Some(actor("sora")),
            target(&format!("{}/pull/{}", pr.repository().name(), pr.number())),
            Timestamp::new(time),
        )
    };
    let activity = |actions, detail, icon, dest: &OpenTarget| {
        Notification::new(
            Content::PullRequestActivity {
                reference: first.clone(),
                title: "Fix".into(),
                actions,
                detail,
            },
            icon,
            Open(dest.clone()),
        )
    };
    let requests = |scope| {
        Notification::new(
            Content::ReviewRequests {
                actor: actor("sora"),
                count: 2,
                scope,
            },
            Icon::PullRequest,
            Panel,
        )
    };
    let state = |blocker, dest: &OpenTarget| {
        Notification::new(
            Content::BecameBlocked {
                reference: first.clone(),
                title: "Fix".into(),
                blocker,
            },
            Icon::PullRequest,
            Open(dest.clone()),
        )
    };
    let reply = event(Replied(2), Some("ken"), &comment, 2);
    let changes = event(ChangesRequested(8), Some("mika"), &review, 3);
    let approval = event(Approved(ready.clone()), Some("mika"), &page, 1);
    let failure = event(BecameBlocked(failed.clone()), None, &check, 1);
    let behind = event(BecameBlocked(Blocker::BehindBase), None, &page, 0);
    let single = activity(
        vec![(actor("sora"), Action::ReviewRequested)],
        Repository(repo.clone()),
        Icon::PullRequest,
        &page,
    );
    let changes_line = (actor("mika"), Action::ChangesRequested);
    let reply_line = (actor("ken"), Action::Replied);
    let approval_line = (actor("mika"), Action::Approved);

    let cases = [
        (
            "review requested",
            vec![request(&first, 1)],
            None,
            vec![single.clone()],
        ),
        (
            "replied",
            vec![reply.clone()],
            None,
            vec![activity(
                vec![reply_line.clone()],
                CommentCount(2),
                Icon::Reply,
                &comment,
            )],
        ),
        (
            "changes requested",
            vec![changes.clone()],
            None,
            vec![activity(
                vec![changes_line.clone()],
                CommentCount(8),
                Icon::PullRequest,
                &review,
            )],
        ),
        (
            "approved ready",
            vec![approval.clone()],
            None,
            vec![activity(
                vec![approval_line.clone()],
                Readiness(ready.clone()),
                Icon::Approved,
                &page,
            )],
        ),
        (
            "approved blocked",
            vec![event(Approved(blocked.clone()), Some("mika"), &page, 1)],
            None,
            vec![activity(
                vec![approval_line.clone()],
                Readiness(blocked),
                Icon::Approved,
                &page,
            )],
        ),
        (
            "approved waiting",
            vec![event(Approved(waiting.clone()), Some("mika"), &page, 1)],
            None,
            vec![activity(
                vec![approval_line.clone()],
                Readiness(waiting.clone()),
                Icon::Approved,
                &page,
            )],
        ),
        (
            "became mergeable",
            vec![event(BecameMergeable, None, &page, 1)],
            None,
            vec![Notification::new(
                Content::BecameMergeable {
                    reference: first.clone(),
                    title: "Fix".into(),
                },
                Icon::Mergeable,
                Open(page.clone()),
            )],
        ),
        (
            "became blocked opens check",
            vec![failure.clone()],
            None,
            vec![state(failed.clone(), &check)],
        ),
        (
            "absence alone",
            vec![reply.clone()],
            Some(&summary),
            vec![Notification::new(
                Content::AbsenceSummary(summary.clone()),
                Icon::PullRequest,
                Panel,
            )],
        ),
        (
            "one login keeps changes but opens earlier reply",
            vec![
                changes.clone(),
                approval.clone(),
                ActivityEvent::new(
                    Replied(5),
                    first.clone(),
                    "Fix".into(),
                    Some(Actor::new(
                        Login::new("mika").unwrap(),
                        ActorKind::Human,
                        "old".into(),
                    )),
                    comment.clone(),
                    Timestamp::new(2),
                ),
            ],
            None,
            vec![activity(
                vec![changes_line.clone()],
                CommentCount(8),
                Icon::PullRequest,
                &comment,
            )],
        ),
        (
            "replies add up and open the earliest comment",
            vec![
                event(
                    Replied(3),
                    Some("amy"),
                    &target("platform/pull/1#issuecomment-4"),
                    4,
                ),
                reply.clone(),
            ],
            None,
            vec![activity(
                vec![reply_line.clone(), (actor("amy"), Action::Replied)],
                CommentCount(5),
                Icon::Reply,
                &comment,
            )],
        ),
        (
            "two people ordered by weight",
            vec![changes.clone(), reply.clone()],
            None,
            vec![activity(
                vec![changes_line.clone(), reply_line.clone()],
                CommentCount(8),
                Icon::PullRequest,
                &comment,
            )],
        ),
        (
            "three people and tied review target",
            vec![
                request(&first, 1),
                changes.clone(),
                event(Replied(2), Some("ken"), &comment, 3),
            ],
            None,
            vec![activity(
                vec![
                    changes_line.clone(),
                    reply_line.clone(),
                    (actor("sora"), Action::ReviewRequested),
                ],
                CommentCount(8),
                Icon::PullRequest,
                &review,
            )],
        ),
        (
            "sum only kept changes in time then input order",
            vec![
                changes.clone(),
                event(ChangesRequested(4), Some("zoe"), &review, 1),
                event(ChangesRequested(1), Some("amy"), &review, 1),
                event(ChangesRequested(6), Some("mika"), &review, 4),
            ],
            None,
            vec![activity(
                vec![
                    (actor("zoe"), Action::ChangesRequested),
                    (actor("amy"), Action::ChangesRequested),
                    changes_line,
                ],
                CommentCount(13),
                Icon::PullRequest,
                &review,
            )],
        ),
        (
            "first approval wins over replies",
            vec![
                event(Approved(waiting), Some("amy"), &page, 4),
                reply.clone(),
                approval.clone(),
            ],
            None,
            vec![activity(
                vec![
                    approval_line,
                    (actor("amy"), Action::Approved),
                    reply_line.clone(),
                ],
                Readiness(ready),
                Icon::Approved,
                &comment,
            )],
        ),
        (
            "distinct requests in group",
            vec![request(&first, 3), request(&second, 2), request(&first, 1)],
            None,
            vec![requests(Scope::Group(key.clone(), repo.clone()))],
        ),
        (
            "missing group in one repository",
            vec![request(&first, 1), request(&third, 2)],
            None,
            vec![requests(Scope::Repository(repo.clone()))],
        ),
        (
            "same key across repositories",
            vec![request(&first, 1), request(&other, 2)],
            None,
            vec![requests(Scope::Repositories(2))],
        ),
        (
            "mute before counting",
            vec![request(&reference("quiet", 1), 1), request(&first, 2)],
            None,
            vec![single.clone()],
        ),
        (
            "duplicate requests on one pull request",
            vec![request(&first, 1), request(&first, 2)],
            None,
            vec![single],
        ),
        (
            "checks before behind, open page",
            vec![behind.clone(), failure.clone()],
            None,
            vec![state(failed, &page)],
        ),
        (
            "conflict before checks",
            vec![
                failure.clone(),
                event(BecameBlocked(Blocker::Conflict), None, &page, 2),
            ],
            None,
            vec![state(Blocker::Conflict, &page)],
        ),
        (
            "folded state sets title and precedes tied request batch",
            vec![
                request(&second, 5),
                ActivityEvent::new(
                    Replied(2),
                    first.clone(),
                    "Later".into(),
                    Some(actor("ken")),
                    comment.clone(),
                    Timestamp::new(2),
                ),
                failure.clone(),
                request(&first, 1),
            ],
            None,
            vec![
                activity(vec![reply_line], CommentCount(2), Icon::Reply, &comment),
                requests(Scope::Group(key, repo)),
            ],
        ),
        (
            "earliest request precedes reply despite input order",
            vec![reply.clone(), request(&third, 4), request(&other, 1)],
            None,
            vec![
                requests(Scope::Repositories(2)),
                activity(
                    vec![(actor("ken"), Action::Replied)],
                    CommentCount(2),
                    Icon::Reply,
                    &comment,
                ),
            ],
        ),
        (
            "ignore missing actor",
            vec![event(Replied(1), None, &comment, 1)],
            None,
            vec![],
        ),
    ];
    for (name, events, summary, expected) in cases {
        assert_eq!(batch(&events, summary, &muted, &groups), expected, "{name}");
    }
}
