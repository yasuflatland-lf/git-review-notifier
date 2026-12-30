mod strategies;

use grn_domain::{
    activity::{
        AbsenceSummary, ActivityEvent, Derivation, Evaluated,
        EventKind::{self, *},
        Previous, derive,
    },
    attention::{
        Attention,
        AttentionCategory::{self, Approved as ApprovedCategory, Respond, Review, TeamRequest},
        Counted, Muted, MutedRepositories,
    },
    identity::{
        Account, Actor, ActorKind, Host, KnownBots, Login, PullRequestRef, RepositoryName, Viewer,
    },
    merge_readiness::{Blocker, Blockers, MergeReadiness, WaitReason, WaitReasons},
    open_target::OpenTarget,
    pull_request::{
        CheckRollup, Comment, CommentId, ConflictState, FailedCheck, FailedChecks, MergeInputs,
        MergeState, PullRequestSnapshot, ReviewId, ReviewOpinion, ReviewVerdict, Snapshot,
    },
    time::Timestamp,
    tracking::TrackedPullRequests,
};
use proptest::prelude::*;
use std::collections::BTreeMap;

const NOW: i64 = 400_000;

fn host() -> Host {
    Host::new("github.com").unwrap()
}

fn login(name: &str) -> Login {
    Login::new(name).unwrap()
}

fn actor(name: &str) -> Actor {
    let kind = if name.ends_with("-bot") {
        ActorKind::Bot
    } else {
        ActorKind::Human
    };
    Actor::new(login(name), kind, format!("https://github.com/{name}.png"))
}

fn target(path: &str) -> OpenTarget {
    OpenTarget::new(&format!("https://github.com/acme/{path}"), &host()).unwrap()
}

fn repo(name: &str) -> RepositoryName {
    RepositoryName::new("acme".into(), name.into()).unwrap()
}

fn pr(name: &str, author: &str) -> PullRequestSnapshot {
    PullRequestSnapshot::new(
        PullRequestRef::new(host(), repo(name), 1).unwrap(),
        format!("Update {name}"),
        target(&format!("{name}/pull/1")),
        actor(author),
        false,
        Timestamp::new(42),
        MergeInputs::new(
            ConflictState::Mergeable,
            MergeState::Clean,
            None,
            CheckRollup::None,
        ),
    )
}

fn comment(name: &str, id: &str, time: i64) -> Comment {
    Comment::new(
        CommentId::new(id.into()),
        actor(name),
        Timestamp::new(time),
        String::new(),
        target(id),
    )
}

fn review(name: &str, id: &str, verdict: ReviewVerdict) -> ReviewOpinion {
    ReviewOpinion::new(
        ReviewId::new(id.into()),
        actor(name),
        verdict,
        Timestamp::new(20),
        target(name),
    )
}

fn ready() -> MergeReadiness {
    MergeReadiness::Ready {
        non_required_check_failed: false,
    }
}

fn blocked(items: Vec<Blocker>) -> MergeReadiness {
    MergeReadiness::Blocked(Blockers::new(items).unwrap())
}

fn item(pr: &PullRequestSnapshot, category: Option<AttentionCategory>) -> Evaluated<'_> {
    let muted = pr.reference().repository().name() == "quiet";
    Evaluated {
        pull_request: pr,
        attention: category.map(|c| {
            Attention::new(
                c,
                Counted::from(!muted && c != TeamRequest),
                Muted::from(muted),
            )
            .unwrap()
        }),
        readiness: ready(),
    }
}

fn sync(previous: Option<(&[Evaluated<'_>], i64)>, current: &[Evaluated<'_>]) -> Derivation {
    derive(
        previous.map(|(items, time)| Previous {
            items,
            fetched_at: Timestamp::new(time),
        }),
        current,
        &Viewer::new(Account::new(host(), login("me"))),
        &KnownBots::new(vec![(login("on-bot"), true), (login("off-bot"), false)]).unwrap(),
        &MutedRepositories::new(vec![(host(), repo("quiet"))]).unwrap(),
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

fn request(pr: &PullRequestSnapshot) -> ActivityEvent {
    event(
        pr,
        ReviewRequested,
        Some(pr.author().clone()),
        pr.target().clone(),
        NOW,
    )
}

#[test]
fn review_requests_and_silent_categories() {
    for (author, before, after, emits) in [
        ("ken", None, Review, true),
        ("off-bot", Some(TeamRequest), Review, true),
        ("me", None, Review, false),
        ("ken", Some(Review), Review, false),
        ("ken", None, TeamRequest, false),
    ] {
        let pull = pr("app", author);
        let old = before.map(|c| item(&pull, Some(c)));
        let result = sync(Some((old.as_slice(), NOW)), &[item(&pull, Some(after))]);
        assert_eq!(
            result.events(),
            emits.then(|| request(&pull)).as_slice(),
            "{author} {before:?} {after:?}"
        );
    }
}

#[test]
fn comments_and_reviews_on_the_viewers_pull_request() {
    let pull = pr("app", "me");
    let old = pull.clone().with_seen_ids(
        [CommentId::new("seen".into())].into(),
        [ReviewId::new("review-old".into())].into(),
    );
    let current = pull
        .clone()
        .with_comments(
            vec![comment("ken", "last", 30), comment("ken", "seen", 40)],
            vec![
                comment("sora", "other", 15),
                comment("ken", "first", 10),
                comment("ken", "latest", 35),
            ],
        )
        .with_reviews(
            vec![],
            vec![
                review("ken", "review-ken", ReviewVerdict::ChangesRequested),
                review("mika", "review-mika", ReviewVerdict::ChangesRequested),
                review("sora", "review-sora", ReviewVerdict::Approved),
                review("old", "review-old", ReviewVerdict::Approved),
            ],
        );
    let readiness = blocked(vec![Blocker::Conflict]);
    let expected = [
        (Replied(3), "ken", target("first"), 10),
        (Replied(1), "sora", target("other"), 15),
        (ChangesRequested(3), "ken", target("ken"), 20),
        (ChangesRequested(0), "mika", target("mika"), 20),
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
        result.event_times(),
        &BTreeMap::from([(pull.reference().clone(), Timestamp::new(NOW))])
    );
}

#[test]
fn another_review_from_the_same_reviewer_is_new() {
    let pull = pr("app", "me");
    let first = review("ken", "R1", ReviewVerdict::Approved);
    let old = pull
        .clone()
        .with_seen_ids(Default::default(), [first.id().clone()].into())
        .with_reviews(vec![], vec![first]);
    let current = pull.with_reviews(vec![], vec![review("ken", "R2", ReviewVerdict::Approved)]);
    let result = sync(Some((&[item(&old, None)], NOW)), &[item(&current, None)]);
    assert_eq!(
        result.events(),
        [event(
            &current,
            Approved(ready()),
            Some(actor("ken")),
            current.target().clone(),
            20
        )]
    );
}

#[test]
fn comment_fetched_after_panel_close_shows_new_activity() {
    let pull = pr("app", "me").with_comments(vec![], vec![comment("ken", "reply", NOW - 2)]);
    let account = Account::new(host(), login("me"));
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
        ("me", "new-bot", false),
        ("me", "off-bot", false),
        ("me", "on-bot", true),
        ("other", "ken", false),
    ] {
        let pull = pr("app", author)
            .with_comments(vec![], vec![comment(name, "reply", 10)])
            .with_reviews(
                vec![],
                vec![review(name, "review-id", ReviewVerdict::Approved)],
            );
        let result = sync(Some((&[], NOW)), &[item(&pull, None)]);
        let expected = if emits {
            vec![
                event(&pull, Replied(1), Some(actor(name)), target("reply"), 10),
                event(
                    &pull,
                    Approved(ready()),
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
    let pull = pr("app", "me");
    let checks = |name: &str| {
        let items = [name, "second"].map(|n| FailedCheck::new(n.into(), target(n)).unwrap());
        Blocker::FailedChecks(FailedChecks::new(items.into()).unwrap())
    };
    let waiting =
        MergeReadiness::Waiting(WaitReasons::new(vec![WaitReason::ChecksRunning]).unwrap());
    let link = pull.target().clone();
    for (before, after, expected) in [
        (
            blocked(vec![Conflict]),
            ready(),
            Some((BecameMergeable, link.clone())),
        ),
        (
            waiting.clone(),
            ready(),
            Some((BecameMergeable, link.clone())),
        ),
        (ready(), ready(), None),
        (ready(), waiting.clone(), None),
        (
            ready(),
            blocked(vec![Conflict, BehindBase]),
            Some((BecameBlocked(Conflict), link.clone())),
        ),
        (
            waiting,
            blocked(vec![BehindBase]),
            Some((BecameBlocked(BehindBase), link.clone())),
        ),
        (
            blocked(vec![Conflict]),
            blocked(vec![Conflict, checks("unit"), BehindBase]),
            Some((BecameBlocked(checks("unit")), target("unit"))),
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
    let quiet = pr("quiet", "ken");
    let app = pr("app", "sora");
    let mine = pr("mine", "me")
        .with_comments(vec![], vec![comment("ken", "reply", 10)])
        .with_reviews(
            vec![],
            vec![review("ken", "review-ken", ReviewVerdict::Approved)],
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
            result.event_times(),
            &if previous.is_some() {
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
        assert_eq!(result.event_times().len(), usize::from(previous.is_some()));
    }
    for fetched in [100_001, NOW + 1] {
        let result = sync(
            Some((&[item(&pr("other", "ken"), Some(Review))], fetched)),
            &current,
        );
        assert_eq!(result.summary(), None);
        assert_eq!(result.event_times(), &times);
        assert_eq!(
            result.events(),
            [
                event(&mine, Replied(1), Some(actor("ken")), target("reply"), 10),
                event(
                    &mine,
                    Approved(ready()),
                    Some(actor("ken")),
                    mine.target().clone(),
                    20
                ),
                request(&quiet),
                request(&app),
            ]
        );
    }
}

fn absence_snapshots() -> impl Strategy<Value = (Snapshot, Snapshot)> {
    // A readiness change needs a standing approval across both syncs.
    let approved = strategies::timestamp().prop_map(|time| {
        let approval = review("ken", "approval", ReviewVerdict::Approved);
        let pull = pr("api", "mika")
            .with_seen_ids(Default::default(), [approval.id().clone()].into())
            .with_reviews(vec![], vec![approval]);
        Snapshot::new(time, strategies::viewer(), vec![pull]).unwrap()
    });
    prop_oneof![
        (strategies::snapshot(), strategies::snapshot()),
        prop_oneof![strategies::snapshot(), approved].prop_map(|s| (s.clone(), s)),
    ]
}

proptest! {
    #![proptest_config(strategies::config())]

    #[test]
    fn a_snapshot_compared_with_itself_has_no_events(
        snapshot in strategies::snapshot(), readiness in proptest::collection::vec(strategies::readiness(), 4),
        bots in strategies::known_bots(), muted in strategies::muted(), elapsed in 1i64..300_000,
    ) {
        let items = strategies::evaluated(&snapshot, &bots, &muted, &readiness);
        let fetched_at = snapshot.fetched_at();
        let now = Timestamp::new(fetched_at.millis() + elapsed);
        let result = derive(Some(Previous { items: &items, fetched_at }), &items,
            snapshot.viewer(), &bots, &muted, now);
        prop_assert!(result.events().is_empty());
        prop_assert_eq!(result.summary(), None);
        prop_assert!(result.event_times().is_empty());
    }

    #[test]
    fn an_absence_keeps_the_times_and_counts_the_events(
        (previous, current) in absence_snapshots(),
        old_readiness in proptest::collection::vec(strategies::readiness(), 4),
        new_readiness in proptest::collection::vec(strategies::readiness(), 4),
        bots in strategies::known_bots(), muted in strategies::muted(), now in strategies::timestamp(),
    ) {
        let old = strategies::evaluated(&previous, &bots, &muted, &old_readiness);
        let new = strategies::evaluated(&current, &bots, &muted, &new_readiness);
        let after = |minutes: i64| {
            let fetched_at = Timestamp::new(now.millis() - minutes * 60_000);
            derive(Some(Previous { items: &old, fetched_at }), &new, current.viewer(), &bots, &muted, now)
        };
        let recent = after(1);
        let absent = after(10);
        let count = recent.events().iter().filter(|e| !muted.contains(e.reference())).count();
        prop_assert!(absent.events().is_empty());
        prop_assert_eq!(absent.event_times(), recent.event_times());
        prop_assert_eq!(absent.summary().map(|s| s.event_count()), (count > 0).then_some(count as u32));
    }
}
