use crate::fixtures::*;
use crate::strategies;

use pr_nudger_domain::{
    activity::{
        AbsenceSummary, ActivityEvent, ApprovalStatus, Derivation, Evaluated,
        EventKind::{self, *},
        Ownership, Previous, derive,
    },
    attention::{
        Attention,
        AttentionCategory::{
            self, Approved as ApprovedCategory, Respond, Review, ReviewFollowUp, TeamRequest,
        },
        Counted, Muted, MutedRepositories,
    },
    departure::{Departure, DepartureOutcome},
    identity::{Actor, KnownBots, Viewer},
    merge_readiness::{Blocker, MergeReadiness, WaitReason},
    notification::{NotificationContent, NotificationIcon, NotificationTarget, batch},
    open_target::OpenTarget,
    pull_request::{
        CommentId, FailedCheck, FailedChecks, PullRequestSnapshot, ReviewId, ReviewVerdict,
        Snapshot,
    },
    time::Timestamp,
    tracking::TrackedPullRequests,
};
use proptest::prelude::*;
use std::collections::{BTreeMap, BTreeSet};

const NOW: i64 = 400_000;

fn item(pr: &PullRequestSnapshot, category: Option<AttentionCategory>) -> Evaluated<'_> {
    let muted = pr.reference().repository().name() == "quiet";
    Evaluated {
        pull_request: pr,
        attention: category.map(|c| {
            Attention::new(
                c,
                Counted::from(!muted && !matches!(c, TeamRequest | ReviewFollowUp)),
                Muted::from(muted),
            )
            .unwrap()
        }),
        readiness: READY,
    }
}

fn sync(previous: Option<(&[Evaluated<'_>], i64)>, current: &[Evaluated<'_>]) -> Derivation {
    with_departures(previous, current, &[])
}

fn with_departures(
    previous: Option<(&[Evaluated<'_>], i64)>,
    current: &[Evaluated<'_>],
    departures: &[Departure],
) -> Derivation {
    derive(
        previous.map(|(items, time)| Previous {
            items,
            fetched_at: Timestamp::new(time),
        }),
        current,
        departures,
        &viewer("me"),
        &KnownBots::new(vec![(login("on[bot]"), true), (login("off[bot]"), false)]).unwrap(),
        &MutedRepositories::new(vec![(host(), repository("quiet"))]).unwrap(),
        Timestamp::new(NOW),
    )
}

fn event(
    pr: &PullRequestSnapshot,
    kind: EventKind,
    actor: Option<Actor>,
    target: OpenTarget,
    time: i64,
) -> ActivityEvent {
    ActivityEvent::new(
        kind,
        pr.reference().clone(),
        pr.title().into(),
        actor,
        target,
        Timestamp::new(time),
    )
}

fn review_request_event(pr: &PullRequestSnapshot) -> ActivityEvent {
    event(
        pr,
        ReviewRequested,
        Some(pr.author().clone()),
        pr.target().clone(),
        NOW,
    )
}

#[test]
fn comments_and_reviews_on_the_viewers_pull_request() {
    let pull = pull_request("app", 1, "me", "Update app", 42);
    let old = pull.clone().with_seen_ids(
        [CommentId::new("seen".into()), CommentId::new("old".into())].into(),
        [ReviewId::new("review-old".into())].into(),
    );
    let current = pull
        .clone()
        .with_comments(
            vec![
                review_thread("last", "ken", 30, ""),
                review_thread("seen", "ken", 40, ""),
            ],
            vec![
                comment("old", "sora", 5, ""),
                comment("other", "sora", 15, ""),
                comment("first", "ken", 10, ""),
                comment("latest", "ken", 35, ""),
            ],
        )
        .with_reviews(
            vec![],
            vec![
                opinion("review-ken", "ken", 20, ReviewVerdict::ChangesRequested),
                opinion("review-mika", "mika", 20, ReviewVerdict::ChangesRequested),
                opinion("review-sora", "sora", 20, ReviewVerdict::Approved),
                opinion("review-old", "old", 20, ReviewVerdict::Approved),
            ],
        );
    let readiness = blocked(vec![Blocker::Conflict]);
    let expected = [
        (Replied(3), "ken", target("first"), 10),
        (Replied(1), "sora", target("other"), 15),
        (ChangesRequested(3), "ken", target("review-ken"), 20),
        (ChangesRequested(0), "mika", target("review-mika"), 20),
        (
            Approved(readiness.clone()),
            "sora",
            pull.target().clone(),
            20,
        ),
    ];
    let result = sync(
        Some((&[item(&old, None)], NOW)),
        &[Evaluated {
            readiness,
            ..item(&current, Some(Respond))
        }],
    );
    assert_eq!(result.events().len(), expected.len());
    for (event, (kind, name, link, time)) in result.events().iter().zip(expected) {
        assert_eq!(event.kind(), &kind);
        assert_eq!(event.reference(), pull.reference());
        assert_eq!(event.title(), pull.title());
        assert_eq!(event.actor(), Some(&actor(name)));
        assert_eq!(event.target(), &link);
        assert_eq!(event.time(), Timestamp::new(time));
    }
    assert_eq!(
        result.into_event_times(),
        BTreeMap::from([(pull.reference().clone(), Timestamp::new(NOW))])
    );
}

#[test]
fn another_review_from_the_same_reviewer_is_new() {
    let pull = pull_request("app", 1, "me", "Update app", 42);
    let first = opinion("R1", "ken", 20, ReviewVerdict::Approved);
    let old = pull
        .clone()
        .with_seen_ids(Default::default(), [first.id().clone()].into())
        .with_reviews(vec![], vec![first]);
    let current = pull.with_reviews(
        vec![],
        vec![opinion("R2", "ken", 20, ReviewVerdict::Approved)],
    );
    let result = sync(Some((&[item(&old, None)], NOW)), &[item(&current, None)]);
    assert_eq!(
        result.events(),
        [event(
            &current,
            Approved(READY),
            Some(actor("ken")),
            current.target().clone(),
            20
        )]
    );
}

#[test]
fn comment_fetched_after_panel_close_shows_new_activity() {
    let pull = pull_request("app", 1, "me", "Update app", 42)
        .with_comments(vec![], vec![comment("reply", "ken", NOW - 2, "")]);
    let account = account("me");
    let mut tracked = TrackedPullRequests::new(account.clone());
    tracked.record_panel_closed(Timestamp::new(NOW - 1));

    let result = sync(Some((&[], NOW - 3)), &[item(&pull, Some(Respond))]);
    let snapshot = Snapshot::new(
        Timestamp::new(NOW),
        Viewer::new(account),
        vec![pull.clone()],
    )
    .unwrap();
    tracked
        .record_sync(snapshot, BTreeMap::new(), result.into_event_times())
        .unwrap();
    assert!(tracked.has_new_activity(pull.reference()));
}

#[test]
fn actor_filtering_on_new_pull_requests() {
    for (author, name, emits) in [
        ("me", "me", false),
        ("me", "new[bot]", false),
        ("me", "off[bot]", false),
        ("me", "on[bot]", true),
        ("other", "ken", false),
    ] {
        let pull = pull_request("app", 1, author, "Update app", 42)
            .with_comments(vec![], vec![comment("reply", name, 10, "")])
            .with_reviews(
                vec![],
                vec![opinion("review-id", name, 20, ReviewVerdict::Approved)],
            );
        let result = sync(Some((&[], NOW)), &[item(&pull, None)]);
        let expected = if emits {
            vec![
                event(&pull, Replied(1), Some(actor(name)), target("reply"), 10),
                event(
                    &pull,
                    Approved(READY),
                    Some(actor(name)),
                    pull.target().clone(),
                    20,
                ),
            ]
        } else {
            vec![]
        };
        assert_eq!(result.events(), expected, "{author} {name}");
    }
}

#[test]
fn readiness_changes_while_approved() {
    use Blocker::{BehindBase, Conflict};
    let pull = pull_request("app", 1, "me", "Update app", 42);
    let checks = |name: &str| {
        let items = [name, "second"].map(|n| FailedCheck::new(n.into(), target(n)).unwrap());
        Blocker::FailedChecks(FailedChecks::new(items.into()).unwrap())
    };
    let waiting = waiting(vec![WaitReason::ChecksRunning]);
    let link = pull.target().clone();
    for (before, after, expected) in [
        (
            blocked(vec![Conflict]),
            READY,
            Some((BecameMergeable, link.clone())),
        ),
        (
            waiting.clone(),
            READY,
            Some((BecameMergeable, link.clone())),
        ),
        (READY, READY, None),
        (READY, waiting.clone(), None),
        (
            READY,
            blocked(vec![Conflict, BehindBase]),
            Some((
                BecameBlocked(Conflict, ApprovalStatus::Approved),
                link.clone(),
            )),
        ),
        (
            waiting,
            blocked(vec![BehindBase]),
            Some((
                BecameBlocked(BehindBase, ApprovalStatus::Approved),
                link.clone(),
            )),
        ),
        (
            blocked(vec![Conflict]),
            blocked(vec![Conflict, checks("unit"), BehindBase]),
            Some((
                BecameBlocked(checks("unit"), ApprovalStatus::Approved),
                target("unit"),
            )),
        ),
        (
            blocked(vec![checks("unit")]),
            blocked(vec![checks("lint")]),
            None,
        ),
    ] {
        let old = Evaluated {
            readiness: before,
            ..item(&pull, Some(ApprovedCategory))
        };
        let new = Evaluated {
            readiness: after,
            ..item(&pull, Some(ApprovedCategory))
        };
        let result = sync(Some((&[old], NOW)), &[new]);
        assert_eq!(
            result.events(),
            expected
                .map(|(kind, link)| event(&pull, kind, None, link, NOW))
                .as_slice()
        );
    }
    for (before, after) in [(Respond, ApprovedCategory), (ApprovedCategory, Respond)] {
        let old = Evaluated {
            readiness: blocked(vec![Conflict]),
            ..item(&pull, Some(before))
        };
        assert!(
            sync(Some((&[old], NOW)), &[item(&pull, Some(after))])
                .events()
                .is_empty()
        );
    }
}

#[test]
fn absence_and_event_times() {
    let quiet = pull_request("quiet", 1, "ken", "Update quiet", 42);
    let app = pull_request("app", 1, "sora", "Update app", 42);
    let mine = pull_request("mine", 1, "me", "Update mine", 42)
        .with_comments(vec![], vec![comment("reply", "ken", 10, "")])
        .with_reviews(
            vec![],
            vec![opinion("review-ken", "ken", 20, ReviewVerdict::Approved)],
        );
    let current = [
        item(&quiet, Some(Review)),
        item(&app, Some(Review)),
        item(&mine, Some(Respond)),
    ];
    let times = BTreeMap::from([
        (quiet.reference().clone(), Timestamp::new(NOW)),
        (app.reference().clone(), Timestamp::new(NOW)),
        (mine.reference().clone(), Timestamp::new(NOW)),
    ]);
    for (previous, count) in [(None, 2), (Some(100_000), 3), (Some(i64::MIN), 3)] {
        let result = sync(previous.map(|t| (&[][..], t)), &current);
        assert!(result.events().is_empty());
        assert_eq!(
            result.summary().map(AbsenceSummary::event_count),
            Some(count)
        );
        assert_eq!(
            result.into_event_times(),
            if previous.is_some() {
                times.clone()
            } else {
                BTreeMap::new()
            }
        );
    }
    for previous in [None, Some((&[][..], 0))] {
        let result = sync(previous, &current[..1]);
        assert!(result.events().is_empty());
        assert_eq!(result.summary(), None);
        assert_eq!(
            result.into_event_times().len(),
            usize::from(previous.is_some())
        );
    }
    for fetched in [100_001, NOW + 1] {
        let result = sync(
            Some((
                &[item(
                    &pull_request("other", 1, "ken", "Update other", 42),
                    Some(Review),
                )],
                fetched,
            )),
            &current,
        );
        assert_eq!(result.summary(), None);
        assert_eq!(
            result.events(),
            [
                event(&mine, Replied(1), Some(actor("ken")), target("reply"), 10),
                event(
                    &mine,
                    Approved(READY),
                    Some(actor("ken")),
                    mine.target().clone(),
                    20
                ),
                review_request_event(&quiet),
                review_request_event(&app),
            ]
        );
        assert_eq!(result.into_event_times(), times);
    }
}

fn after_gap(
    old: &[Evaluated<'_>],
    new: &[Evaluated<'_>],
    departures: &[Departure],
    bots: &KnownBots,
    muted: &MutedRepositories,
    gap: i64,
) -> Derivation {
    let previous = Previous {
        items: old,
        fetched_at: Timestamp::new(strategies::SYNC_TIME - gap),
    };
    derive(
        Some(previous),
        new,
        departures,
        &strategies::viewer(),
        bots,
        muted,
        Timestamp::new(strategies::SYNC_TIME),
    )
}

fn is_departure(event: &ActivityEvent) -> bool {
    matches!(event.kind(), Merged(_) | Closed)
}

fn category(item: &Evaluated<'_>) -> Option<AttentionCategory> {
    item.attention.as_ref().map(Attention::category)
}

proptest! {
    #![proptest_config(strategies::config())]

    #[test]
    fn seen_ids_are_the_previous_ones_plus_everything_in_the_entry(
        previous in proptest::option::of(strategies::pull_request(reference("repo", 1))),
        entry in strategies::pull_request(reference("repo", 1)),
        thread_ids in proptest::collection::btree_set(
            (0..6u8).prop_map(|id| CommentId::new(format!("thread-{id}"))), 0..=3,
        ),
    ) {
        let comments: BTreeSet<_> = previous.iter()
            .flat_map(|old| old.seen_comments())
            .chain(&thread_ids)
            .chain(entry.top_level_comments().iter().map(|c| c.id()))
            .cloned().collect();
        let reviews: BTreeSet<_> = previous.iter()
            .flat_map(|old| old.seen_reviews())
            .chain(entry.opinions().iter().map(|r| r.id()))
            .cloned().collect();

        let snapshot = entry.with_seen_since(previous.as_ref(), thread_ids);
        prop_assert_eq!(snapshot.seen_comments(), &comments);
        prop_assert_eq!(snapshot.seen_reviews(), &reviews);
    }

    #[test]
    fn the_same_snapshot_twice_is_silent(
        pair in strategies::sync_pair(), bots in strategies::known_bots(), muted in strategies::muted(),
    ) {
        let old = strategies::evaluated_from_inputs(&pair.current, &[], &bots, &muted);
        let new = strategies::evaluated_from_inputs(&pair.current, &old, &bots, &muted);
        for gap in [60_000, 600_000] {
            let result = after_gap(&old, &new, &[], &bots, &muted, gap);
            prop_assert!(result.events().is_empty());
            prop_assert_eq!(result.summary(), None);
            prop_assert!(result.into_event_times().is_empty());
        }
    }

    #[test]
    fn an_absence_starts_at_five_minutes_and_keeps_only_departures(
        pair in strategies::sync_pair(), bots in strategies::known_bots(), muted in strategies::muted(),
    ) {
        let old = strategies::evaluated_from_inputs(&pair.previous, &[], &bots, &muted);
        let new = strategies::evaluated_from_inputs(&pair.current, &old, &bots, &muted);
        let recent = after_gap(&old, &new, &pair.departures, &bots, &muted, 299_999);
        let absent = after_gap(&old, &new, &pair.departures, &bots, &muted, 300_000);
        prop_assert_eq!(recent.summary(), None);
        let departures = recent.events().iter().filter(|e| is_departure(e));
        prop_assert!(absent.events().iter().eq(departures));
        let count = recent.events().iter()
            .filter(|e| !is_departure(e) && !muted.contains(e.reference())).count() as u32;
        prop_assert_eq!(absent.summary().map(AbsenceSummary::event_count), (count > 0).then_some(count));
        prop_assert_eq!(absent.into_event_times(), recent.into_event_times());
    }

    #[test]
    fn events_follow_from_the_two_snapshots(
        pair in strategies::sync_pair(), bots in strategies::known_bots(), muted in strategies::muted(),
    ) {
        let old = strategies::evaluated_from_inputs(&pair.previous, &[], &bots, &muted);
        let new = strategies::evaluated_from_inputs(&pair.current, &old, &bots, &muted);
        let result = after_gap(&old, &new, &pair.departures, &bots, &muted, 60_000);
        let me = pair.current.viewer().account().login();
        let now = Timestamp::new(strategies::SYNC_TIME);
        let events = result.events();
        prop_assert_eq!(result.summary(), None);
        prop_assert!(events.iter().filter(|e| !is_departure(e)).map(ActivityEvent::time).is_sorted());

        let previous = |r| old.iter().find(|item| item.pull_request.reference() == r);
        let mut times = BTreeMap::new();
        let mut blocker_events = BTreeSet::new();
        let mut requests = BTreeSet::new();
        for event in events {
            let reference = event.reference();
            prop_assert_ne!(event.actor().map(Actor::login), Some(me));
            let before = previous(reference);
            let current = new.iter().find(|item| item.pull_request.reference() == reference);
            if is_departure(event) {
                prop_assert!(current.is_none());
                prop_assert!(before.is_some());
                prop_assert!(pair.departures.iter().any(|d| d.reference() == reference));
                continue;
            }

            times.insert(reference.clone(), now);
            let item = current.expect("open event needs a current pull request");
            let pr = item.pull_request;
            let mine = pr.author().login() == me;
            prop_assert_ne!(category(item), Some(TeamRequest));
            match event.kind() {
                ReviewRequested => {
                    requests.insert(reference);
                    prop_assert_eq!(event.actor(), Some(pr.author()));
                    prop_assert_eq!(event.target(), pr.target());
                    prop_assert_eq!(event.time(), now);
                }
                Replied(count) => {
                    prop_assert!(*count >= 1);
                    prop_assert!(event.actor().is_some_and(|a| bots.treats_as_human(a)));
                    prop_assert!(mine || (category(item) == Some(ReviewFollowUp) && before.is_some()));
                }
                ChangesRequested(_) | Approved(_) => {
                    prop_assert!(mine);
                    prop_assert!(event.actor().is_some_and(|a| bots.treats_as_human(a)));
                }
                BecameMergeable => {
                    prop_assert!(mine);
                    prop_assert!(matches!(item.readiness, MergeReadiness::Ready { .. }), "ready now");
                    prop_assert!(matches!(
                        before.map(|old| &old.readiness),
                        Some(MergeReadiness::Waiting(_) | MergeReadiness::Blocked(_))
                    ));
                }
                BecameBlocked(..) => {
                    prop_assert!(mine);
                    prop_assert!(event.actor().is_none());
                    prop_assert!(blocker_events.insert(reference));
                }
                Merged(_) | Closed => unreachable!(),
            }
        }
        for item in &new {
            let reference = item.pull_request.reference();
            let entered_review = category(item) == Some(Review)
                && previous(reference).and_then(category) != Some(Review);
            prop_assert_eq!(requests.contains(reference), entered_review);
        }
        prop_assert_eq!(result.into_event_times(), times);
    }

    #[test]
    fn departures_are_announced_by_ownership_and_category(
        pair in strategies::sync_pair(), bots in strategies::known_bots(), muted in strategies::muted(),
    ) {
        let old = strategies::evaluated_from_inputs(&pair.previous, &[], &bots, &muted);
        let new = strategies::evaluated_from_inputs(&pair.current, &old, &bots, &muted);
        let result = after_gap(&old, &new, &pair.departures, &bots, &muted, 60_000);
        let me = pair.current.viewer().account().login();
        for departure in &pair.departures {
            let reference = departure.reference();
            let previous = old.iter().find(|item| item.pull_request.reference() == reference);
            let eligible = previous.is_some_and(|item| {
                item.pull_request.author().login() == me
                    || (departure.outcome() == DepartureOutcome::Merged
                        && matches!(category(item), Some(Review | ReviewFollowUp)))
            });
            let announced = result.events().iter().any(|e| is_departure(e) && e.reference() == reference);
            prop_assert_eq!(announced, eligible && departure.by().map(Actor::login) != Some(me));
        }
        let times = result.into_event_times();
        for departure in &pair.departures {
            prop_assert!(!times.contains_key(departure.reference()));
        }
    }
}

#[test]
fn early_blockers_are_announced_once_until_cleared() {
    use pr_nudger_domain::pull_request::{CheckRollup, MergeState};
    let failed = CheckRollup::Failing(check_failure());
    let draft = with_checks("me", true, MergeState::Dirty, failed.clone());
    let dirty = with_checks("me", false, MergeState::Dirty, failed.clone());
    let red = with_checks("me", false, MergeState::Unstable, failed);
    let green = with_checks("me", false, MergeState::Clean, CheckRollup::Passing);
    fn evaluate(pr: &PullRequestSnapshot) -> Evaluated<'_> {
        Evaluated {
            readiness: pr_nudger_domain::merge_readiness::evaluate(pr, None),
            ..item(pr, Some(Respond))
        }
    }
    fn changes(old: Option<&PullRequestSnapshot>, current: &PullRequestSnapshot) -> Derivation {
        sync(
            Some((old.map(evaluate).as_slice(), NOW)),
            &[evaluate(current)],
        )
    }
    assert!(changes(None, &draft).events().is_empty());
    assert!(sync(None, &[evaluate(&red)]).events().is_empty());
    for old in [None, Some(&draft)] {
        let events = changes(old, &dirty);
        assert_eq!(
            events.events(),
            &[event(
                &dirty,
                BecameBlocked(Blocker::Conflict, ApprovalStatus::BeforeApproval),
                None,
                dirty.target().clone(),
                NOW
            )]
        );
    }
    for old in [None, Some(&green)] {
        let events = changes(old, &red);
        assert_eq!(
            events.events(),
            &[event(
                &red,
                BecameBlocked(
                    Blocker::FailedChecks(check_failure()),
                    ApprovalStatus::BeforeApproval
                ),
                None,
                target("lint"),
                NOW
            )]
        );
    }
    assert!(changes(Some(&red), &red).events().is_empty());
    assert!(changes(Some(&red), &green).events().is_empty());
    let discussion = red.with_comments(vec![], vec![comment("c", "ann", 10, "reply")]);
    assert!(matches!(
        changes(None, &discussion)
            .events()
            .iter()
            .map(ActivityEvent::kind)
            .collect::<Vec<_>>()
            .as_slice(),
        [Replied(1), BecameBlocked(_, ApprovalStatus::BeforeApproval)]
    ));
    let approved = discussion.with_reviews(
        vec![],
        vec![opinion("r", "ken", 11, ReviewVerdict::Approved)],
    );
    assert!(
        !changes(None, &approved)
            .events()
            .iter()
            .any(|e| matches!(e.kind(), BecameBlocked(..)))
    );
}

#[test]
fn follow_up_counts_only_new_replies_on_previously_seen_pull_requests() {
    use pr_nudger_domain::notification::batch;
    let old = pull_request("quiet", 1, "ken", "Fix", 1)
        .with_seen_ids([CommentId::new("seen".into())].into(), Default::default());
    let current = old.clone().with_comments(
        vec![
            participated_thread("seen", "ken", 1),
            participated_thread("latest", "ken", 4),
            participated_thread("first", "ken", 2),
            review_thread("unrelated", "ann", 3, ""),
        ],
        vec![],
    );
    let items = [item(&current, Some(ReviewFollowUp))];
    assert!(sync(Some((&[], NOW - 1)), &items).events().is_empty());
    let result = sync(Some((&[item(&old, None)], NOW - 1)), &items);
    assert_eq!(
        result.events(),
        [event(
            &current,
            Replied(2),
            Some(actor("ken")),
            target("first"),
            2
        )]
    );
    let muted = MutedRepositories::new(vec![(host(), repository("quiet"))]).unwrap();
    assert!(batch(result.events(), None, &muted, &BTreeMap::new()).is_empty());
    assert_eq!(
        batch(
            result.events(),
            None,
            &MutedRepositories::default(),
            &BTreeMap::new()
        )
        .len(),
        1
    );
    assert_eq!(
        result.into_event_times()[current.reference()],
        Timestamp::new(NOW)
    );
}

#[test]
fn a_follow_up_reply_is_announced_once_even_if_the_category_stays_the_same() {
    let before = pull_request("repo", 1, "ken", "Fix", 1)
        .with_comments(vec![participated_thread("first", "ken", 1)], vec![])
        .with_seen_ids([CommentId::new("first".into())].into(), Default::default());
    let current = before
        .clone()
        .with_comments(vec![participated_thread("reply", "ken", 2)], vec![])
        .with_seen_ids(
            [
                CommentId::new("first".into()),
                CommentId::new("reply".into()),
            ]
            .into(),
            Default::default(),
        );
    let items = [item(&current, Some(ReviewFollowUp))];
    let previous = [item(&before, Some(ReviewFollowUp))];
    assert_eq!(
        sync(Some((&previous, NOW - 1)), &items).events(),
        [event(
            &current,
            Replied(1),
            Some(actor("ken")),
            target("reply"),
            2
        )]
    );
    assert!(sync(Some((&items, NOW - 1)), &items).events().is_empty());
}

#[test]
fn departures_use_previous_ownership_and_category() {
    use DepartureOutcome as Outcome;
    for (author, category, outcome, expected) in [
        ("me", None, Outcome::Merged, Some(Merged(Ownership::Viewer))),
        (
            "me",
            Some(Respond),
            Outcome::Merged,
            Some(Merged(Ownership::Viewer)),
        ),
        ("me", None, Outcome::Closed, Some(Closed)),
        (
            "ken",
            Some(Review),
            Outcome::Merged,
            Some(Merged(Ownership::Other(actor("ken")))),
        ),
        (
            "ken",
            Some(ReviewFollowUp),
            Outcome::Merged,
            Some(Merged(Ownership::Other(actor("ken")))),
        ),
        ("ken", Some(TeamRequest), Outcome::Merged, None),
        ("ken", None, Outcome::Merged, None),
        ("ken", Some(Review), Outcome::Closed, None),
    ] {
        let pr = pull_request("api", 1, author, "Fix", 1);
        let old = [item(&pr, category)];
        for by in [
            None,
            Some(actor("mika")),
            Some(actor("off[bot]")),
            Some(actor("on[bot]")),
            Some(actor("me")),
        ] {
            let departure = Departure::new(pr.reference().clone(), outcome, by.clone());
            let result = with_departures(Some((&old, NOW - 1)), &[], &[departure]);
            let wanted = expected
                .clone()
                .filter(|_| by != Some(actor("me")))
                .map(|kind| event(&pr, kind, by, pr.target().clone(), NOW));
            assert_eq!(result.events(), wanted.as_slice());
            assert!(result.into_event_times().is_empty());
        }
    }
}

#[test]
fn departures_need_a_previous_pull_request() {
    let departures = [Departure::new(
        reference("api", 1),
        DepartureOutcome::Merged,
        None,
    )];
    for previous in [None, Some((&[][..], NOW - 1))] {
        assert!(
            with_departures(previous, &[], &departures)
                .events()
                .is_empty()
        );
    }
}

#[test]
fn departures_keep_input_order_and_skip_muted_before_the_limit() {
    let requests: Vec<_> = [9, 8, 7, 6, 5, 4, 3, 2]
        .into_iter()
        .map(|n| pull_request(if n == 8 { "quiet" } else { "api" }, n, "me", "Fix", 1))
        .collect();
    let old: Vec<_> = requests.iter().map(|pr| item(pr, None)).collect();
    let departures: Vec<_> = requests
        .iter()
        .map(|pr| Departure::new(pr.reference().clone(), DepartureOutcome::Closed, None))
        .collect();
    let review = pull_request("api", 10, "ken", "Review", 1);
    let muted = MutedRepositories::new(vec![(host(), repository("quiet"))]).unwrap();
    for (then, current) in [
        (0, vec![item(&review, Some(Review))]),
        (0, vec![]),
        (NOW - 1, vec![]),
    ] {
        let result = with_departures(Some((&old, then)), &current, &departures);
        assert_eq!(result.events().len(), 8);
        assert_eq!(
            result.summary().map(AbsenceSummary::event_count),
            (!current.is_empty()).then_some(1)
        );
        let notifications = batch(result.events(), result.summary(), &muted, &BTreeMap::new());
        let mut sent = notifications.iter();
        if let Some(summary) = result.summary() {
            assert_eq!(
                sent.next().unwrap().content(),
                &NotificationContent::AbsenceSummary(summary.clone())
            );
        }
        for n in [9, 7, 6, 5, 4] {
            let notice = sent.next().unwrap();
            assert_eq!(
                notice.content(),
                &NotificationContent::Closed {
                    reference: reference("api", n),
                    title: "Fix".into(),
                    by: None
                }
            );
            assert_eq!(
                notice.target(),
                &NotificationTarget::Open(target(&format!("api/pull/{n}")))
            );
            assert_eq!(notice.icon(), NotificationIcon::PullRequest);
        }
        let more = sent.next().unwrap();
        assert_eq!(more.content(), &NotificationContent::MoreDepartures(2));
        assert_eq!(more.target(), &NotificationTarget::Panel);
        assert_eq!(more.icon(), NotificationIcon::PullRequest);
        assert_eq!(sent.next(), None);
        assert_eq!(result.into_event_times().len(), current.len());
    }
}

#[test]
fn merge_replaces_approval_even_without_an_actor() {
    let pr = pull_request("api", 1, "me", "Fix", 1);
    let approved = pr.clone().with_reviews(
        vec![],
        vec![opinion("approval", "ken", 1, ReviewVerdict::Approved)],
    );
    let result = with_departures(
        Some((&[item(&pr, None)], NOW - 1)),
        &[item(&approved, Some(ApprovedCategory))],
        &[Departure::new(
            pr.reference().clone(),
            DepartureOutcome::Merged,
            None,
        )],
    );
    assert_eq!(result.events().len(), 2);
    let sent = batch(
        result.events(),
        result.summary(),
        &MutedRepositories::default(),
        &BTreeMap::new(),
    );
    assert!(result.into_event_times().is_empty());
    assert_eq!(sent.len(), 1);
    assert_eq!(
        sent[0].content(),
        &NotificationContent::Merged {
            reference: pr.reference().clone(),
            title: "Fix".into(),
            by: None,
            ownership: Ownership::Viewer
        }
    );
    assert_eq!(sent[0].icon(), NotificationIcon::Mergeable);
    assert_eq!(
        sent[0].target(),
        &NotificationTarget::Open(pr.target().clone())
    );
}
