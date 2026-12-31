use crate::fixtures::*;
use crate::strategies;

use grn_domain::{
    activity::{AbsenceSummary, ActivityEvent, ApprovalStatus, EventKind::*, Previous, derive},
    attention::{Action, MutedRepositories},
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
    pull_request::{FailedCheck, FailedChecks},
    time::Timestamp,
};
use proptest::prelude::*;
use std::collections::BTreeMap;

#[test]
fn icon_follows_the_content() {
    let pr = reference("platform", 1);
    let page = target("platform/pull/1");
    let activity = |action, detail, rest| {
        Notification::pull_request_activity(
            pr.clone(),
            "Fix".into(),
            (actor("mika"), action),
            rest,
            detail,
            page.clone(),
        )
    };
    let cases = [
        (
            activity(
                Action::Approved,
                Readiness(READY),
                vec![(actor("ken"), Action::Replied)],
            ),
            Icon::Approved,
        ),
        (
            activity(Action::Replied, CommentCount(2), vec![]),
            Icon::Reply,
        ),
        (
            activity(
                Action::ReviewRequested,
                Repository(pr.repository().clone()),
                vec![],
            ),
            Icon::PullRequest,
        ),
        (
            activity(Action::ChangesRequested, CommentCount(1), vec![]),
            Icon::PullRequest,
        ),
        (
            Notification::became_mergeable(pr.clone(), "Fix".into(), page.clone()),
            Icon::Mergeable,
        ),
        (
            Notification::became_blocked(
                pr.clone(),
                "Fix".into(),
                Blocker::Conflict,
                ApprovalStatus::Approved,
                page,
            ),
            Icon::PullRequest,
        ),
        (
            Notification::review_requests(
                actor("sora"),
                2,
                Scope::Repository(pr.repository().clone()),
            ),
            Icon::PullRequest,
        ),
        (
            Notification::absence_summary(AbsenceSummary::new(6).unwrap()),
            Icon::PullRequest,
        ),
    ];
    for (notification, expected) in cases {
        assert_eq!(notification.icon(), expected, "{notification:?}");
    }
}

#[test]
fn batches_one_sync() {
    let first = reference("platform", 1);
    let second = reference("platform", 2);
    let third = reference("platform", 3);
    let fourth = reference("platform", 4);
    let other = reference("tools", 1);
    let repo = first.repository().clone();
    let key = GroupKey::new("PLA-482".into()).unwrap();
    let groups = BTreeMap::from([
        (first.clone(), key.clone()),
        (second.clone(), key.clone()),
        (fourth.clone(), GroupKey::new("PLA-500".into()).unwrap()),
        (other.clone(), key.clone()),
    ]);
    let muted = MutedRepositories::new(vec![(
        first.host().clone(),
        reference("quiet", 1).repository().clone(),
    )])
    .unwrap();
    let page = target("platform/pull/1");
    let comment = target("platform/pull/1#issuecomment-2");
    let second_comment = target("platform/pull/2#issuecomment-5");
    let review = target("platform/pull/1#pullrequestreview-3");
    let check = target("platform/actions/runs/4");
    let failed = Blocker::FailedChecks(
        FailedChecks::new(vec![
            FailedCheck::new("lint".into(), check.clone()).unwrap(),
        ])
        .unwrap(),
    );
    let blocked = blocked(vec![failed.clone()]);
    let waiting = waiting(vec![WaitReason::MoreApprovalsNeeded]);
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
    let review_request = |who: &str, pr: &PullRequestRef, time| {
        ActivityEvent::new(
            ReviewRequested,
            pr.clone(),
            "Fix".into(),
            Some(actor(who)),
            target(&format!("{}/pull/{}", pr.repository().name(), pr.number())),
            Timestamp::new(time),
        )
    };
    let activity_for =
        |pr: &PullRequestRef, title: &str, actions: Vec<_>, detail, icon, dest: &OpenTarget| {
            let mut actions = actions.into_iter();
            (
                Notification::pull_request_activity(
                    pr.clone(),
                    title.into(),
                    actions.next().unwrap(),
                    actions.collect(),
                    detail,
                    dest.clone(),
                ),
                icon,
                Open(dest.clone()),
            )
        };
    let activity =
        |actions, detail, icon, dest| activity_for(&first, "Fix", actions, detail, icon, dest);
    let requests = |who: &str, count, scope| {
        (
            Notification::review_requests(actor(who), count, scope),
            Icon::PullRequest,
            Panel,
        )
    };
    let state = |blocker, dest: &OpenTarget| {
        (
            Notification::became_blocked(
                first.clone(),
                "Fix".into(),
                blocker,
                ApprovalStatus::Approved,
                dest.clone(),
            ),
            Icon::PullRequest,
            Open(dest.clone()),
        )
    };
    let reply = event(Replied(2), Some("ken"), &comment, 2);
    let changes = event(ChangesRequested(8), Some("mika"), &review, 3);
    let approval = event(Approved(READY), Some("mika"), &page, 1);
    let failure = event(
        BecameBlocked(failed.clone(), ApprovalStatus::Approved),
        None,
        &check,
        1,
    );
    let behind = event(
        BecameBlocked(Blocker::BehindBase, ApprovalStatus::Approved),
        None,
        &page,
        0,
    );
    let single = activity(
        vec![(actor("sora"), Action::ReviewRequested)],
        Repository(repo.clone()),
        Icon::PullRequest,
        &page,
    );
    let changes_line = (actor("mika"), Action::ChangesRequested);
    let reply_line = (actor("ken"), Action::Replied);
    let approval_line = (actor("mika"), Action::Approved);

    let approved = activity(
        vec![approval_line.clone()],
        Readiness(READY),
        Icon::Approved,
        &page,
    );

    let cases = [
        (
            "review requested",
            vec![review_request("sora", &first, 1)],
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
            vec![approved.clone()],
        ),
        (
            "separate pull requests in event order",
            vec![
                event(Approved(READY), Some("mika"), &page, 2),
                ActivityEvent::new(
                    Replied(2),
                    second.clone(),
                    "Refactor".into(),
                    Some(actor("ken")),
                    second_comment.clone(),
                    Timestamp::new(1),
                ),
            ],
            None,
            vec![
                activity_for(
                    &second,
                    "Refactor",
                    vec![reply_line.clone()],
                    CommentCount(2),
                    Icon::Reply,
                    &second_comment,
                ),
                approved,
            ],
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
            vec![(
                Notification::became_mergeable(first.clone(), "Fix".into(), page.clone()),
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
            vec![(
                Notification::absence_summary(summary.clone()),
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
                    Some(Actor::new(login("mika"), ActorKind::Human, "old".into())),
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
                review_request("sora", &first, 1),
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
                Readiness(READY),
                Icon::Approved,
                &comment,
            )],
        ),
        (
            "distinct requests in group",
            vec![
                review_request("sora", &first, 3),
                review_request("sora", &second, 2),
                review_request("sora", &first, 1),
            ],
            None,
            vec![requests("sora", 2, Scope::Group(key.clone(), repo.clone()))],
        ),
        (
            "requests combined per requester in event order",
            vec![
                review_request("renovate", &third, 2),
                review_request("sora", &first, 1),
                review_request("sora", &second, 3),
                review_request("renovate", &other, 4),
            ],
            None,
            vec![
                requests("sora", 2, Scope::Group(key.clone(), repo.clone())),
                requests("renovate", 2, Scope::Repositories(2)),
            ],
        ),
        (
            "different groups in one repository",
            vec![
                review_request("sora", &first, 1),
                review_request("sora", &fourth, 2),
            ],
            None,
            vec![requests("sora", 2, Scope::Repository(repo.clone()))],
        ),
        (
            "missing group in one repository",
            vec![
                review_request("sora", &first, 1),
                review_request("sora", &third, 2),
            ],
            None,
            vec![requests("sora", 2, Scope::Repository(repo.clone()))],
        ),
        (
            "same key across repositories",
            vec![
                review_request("sora", &first, 1),
                review_request("sora", &other, 2),
            ],
            None,
            vec![requests("sora", 2, Scope::Repositories(2))],
        ),
        (
            "three pull requests in two repositories",
            vec![
                review_request("sora", &first, 1),
                review_request("sora", &second, 2),
                review_request("sora", &other, 3),
            ],
            None,
            vec![requests("sora", 3, Scope::Repositories(2))],
        ),
        (
            "mute before counting",
            vec![
                review_request("sora", &reference("quiet", 1), 1),
                review_request("sora", &first, 2),
            ],
            None,
            vec![single.clone()],
        ),
        (
            "duplicate requests on one pull request",
            vec![
                review_request("sora", &first, 1),
                review_request("sora", &first, 2),
            ],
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
                event(
                    BecameBlocked(Blocker::Conflict, ApprovalStatus::Approved),
                    None,
                    &page,
                    2,
                ),
            ],
            None,
            vec![state(Blocker::Conflict, &page)],
        ),
        (
            "folded state sets title and precedes tied request batch",
            vec![
                review_request("sora", &second, 5),
                ActivityEvent::new(
                    Replied(2),
                    first.clone(),
                    "Later".into(),
                    Some(actor("ken")),
                    comment.clone(),
                    Timestamp::new(2),
                ),
                failure.clone(),
                review_request("sora", &first, 1),
            ],
            None,
            vec![
                activity(vec![reply_line], CommentCount(2), Icon::Reply, &comment),
                requests("sora", 2, Scope::Group(key, repo)),
            ],
        ),
        (
            "earliest request precedes reply despite input order",
            vec![
                reply.clone(),
                review_request("sora", &third, 4),
                review_request("sora", &other, 1),
            ],
            None,
            vec![
                requests("sora", 2, Scope::Repositories(2)),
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
        let actual: Vec<_> = batch(&events, summary, &muted, &groups)
            .into_iter()
            .map(|notification| {
                let icon = notification.icon();
                let target = notification.target().clone();
                (notification, icon, target)
            })
            .collect();
        assert_eq!(actual, expected, "{name}");
    }
}

fn sync_events() -> impl Strategy<Value = (Vec<ActivityEvent>, MutedRepositories)> {
    (
        strategies::sync_pair(),
        strategies::known_bots(),
        strategies::muted(),
    )
        .prop_map(|(pair, bots, muted)| {
            let old = strategies::evaluated_from_inputs(&pair.previous, &[], &bots, &muted);
            let new = strategies::evaluated_from_inputs(&pair.current, &old, &bots, &muted);
            let result = derive(
                Some(Previous {
                    items: &old,
                    fetched_at: pair.previous.fetched_at(),
                }),
                &new,
                &pair.departures,
                pair.current.viewer(),
                &bots,
                &muted,
                pair.current.fetched_at(),
            );
            (result.events().to_vec(), muted)
        })
}

proptest! {
    #![proptest_config(strategies::config())]

    #[test]
    fn an_absence_summary_replaces_non_departure_events(
        (events, muted) in sync_events(), count in 1u32..=u32::MAX,
    ) {
        let summary = AbsenceSummary::new(count).unwrap();
        let notifications = batch(&events, Some(&summary), &muted, &BTreeMap::new());
        prop_assert_eq!(notifications[0].content(), &Content::AbsenceSummary(summary));
        let departures: Vec<_> = batch(&events, None, &muted, &BTreeMap::new())
            .into_iter()
            .filter(|notification| matches!(
                notification.content(),
                Content::Merged { .. } | Content::Closed { .. } | Content::MoreDepartures(_)
            ))
            .collect();
        prop_assert_eq!(&notifications[1..], departures.as_slice());
    }

    #[test]
    fn muted_events_change_nothing((events, muted) in sync_events()) {
        let visible: Vec<_> = events.iter().filter(|e| !muted.contains(e.reference())).cloned().collect();
        prop_assume!(visible.len() < events.len());
        let groups = BTreeMap::new();
        prop_assert_eq!(batch(&events, None, &muted, &groups), batch(&visible, None, &muted, &groups));
    }

    #[test]
    fn batches_are_no_larger_than_their_events((events, muted) in sync_events()) {
        let notifications = batch(&events, None, &muted, &BTreeMap::new());
        prop_assert!(notifications.len() <= events.len());
        for notification in notifications {
            if let Content::ReviewRequests { count, .. } = notification.content() {
                prop_assert!(*count >= 2);
            }
        }
    }
}

#[test]
fn a_blocker_before_approval_keeps_its_target_and_approval_status() {
    let check = target("lint");
    let event = ActivityEvent::new(
        BecameBlocked(
            Blocker::FailedChecks(check_failure()),
            ApprovalStatus::BeforeApproval,
        ),
        reference("repo", 1),
        "Fix".into(),
        None,
        check.clone(),
        Timestamp::new(1),
    );
    let notifications = batch(
        &[event],
        None,
        &MutedRepositories::default(),
        &BTreeMap::new(),
    );
    let [notification] = notifications.as_slice() else {
        panic!()
    };
    assert!(matches!(
        notification.content(),
        Content::BecameBlocked {
            approval: ApprovalStatus::BeforeApproval,
            ..
        }
    ));
    assert_eq!(notification.target(), &Open(check));
    assert_eq!(notification.icon(), Icon::PullRequest);
}
