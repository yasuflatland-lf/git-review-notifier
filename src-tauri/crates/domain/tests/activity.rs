use grn_domain::{
    activity::{
        AbsenceSummary, ActivityEvent, Derivation, Evaluated, EventKind::*, Previous, derive,
    },
    attention::{
        Attention,
        AttentionCategory::{self, Approved as ApprovedCategory, Respond, Review, TeamRequest},
    },
    identity::{Account, Actor, ActorKind, Host, Login, PullRequestRef, RepositoryName, Viewer},
    merge_readiness::{Blocker, Blockers, FailedCheck, MergeReadiness, WaitReason, WaitReasons},
    open_target::OpenTarget,
    pull_request::{
        CheckRollup, Comment, CommentId, ConflictState, MergeInputs, MergeState,
        PullRequestSnapshot, ReviewId, ReviewOpinion, ReviewVerdict,
    },
    settings::{KnownBots, MutedRepositories},
    time::Timestamp,
};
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

fn review(name: &str, verdict: ReviewVerdict) -> ReviewOpinion {
    ReviewOpinion::new(
        ReviewId::new(name.into()),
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
        attention: category.map(|c| Attention::new(c, !muted && c != TeamRequest, muted).unwrap()),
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

fn request(pr: &PullRequestSnapshot) -> ActivityEvent {
    ActivityEvent::new(
        ReviewRequested,
        pr.reference().clone(),
        pr.title().into(),
        Some(pr.author().clone()),
        pr.target().clone(),
        Timestamp::new(NOW),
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
            result.events,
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
        [ReviewId::new("old".into())].into(),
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
                review("ken", ReviewVerdict::ChangesRequested),
                review("mika", ReviewVerdict::ChangesRequested),
                review("sora", ReviewVerdict::Approved),
                review("old", ReviewVerdict::Approved),
            ],
        );
    let readiness = blocked(vec![Blocker::Conflict]);
    let expected = [
        (Replied(1), "sora", target("other"), 15),
        (ChangesRequested(3), "ken", target("ken"), 20),
        (ChangesRequested(0), "mika", target("mika"), 20),
        (
            Approved(readiness.clone()),
            "sora",
            pull.target().clone(),
            20,
        ),
        (Replied(3), "ken", target("first"), 35),
    ];
    let result = sync(
        Some((&[item(&old, None)], NOW)),
        &[Evaluated {
            readiness,
            ..item(&current, Some(Respond))
        }],
    );
    assert_eq!(result.events.len(), expected.len());
    for (event, (kind, name, link, time)) in result.events.iter().zip(expected) {
        assert_eq!(event.kind(), &kind);
        assert_eq!(event.reference(), pull.reference());
        assert_eq!(event.title(), pull.title());
        assert_eq!(event.actor(), Some(&actor(name)));
        assert_eq!(event.target(), &link);
        assert_eq!(event.time(), Timestamp::new(time));
    }
    assert_eq!(
        result.event_times,
        BTreeMap::from([(pull.reference().clone(), Timestamp::new(35))])
    );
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
            .with_reviews(vec![], vec![review(name, ReviewVerdict::Approved)]);
        let result = sync(Some((&[], NOW)), &[item(&pull, None)]);
        let expected = if emits {
            vec![
                ActivityEvent::new(
                    Replied(1),
                    pull.reference().clone(),
                    pull.title().into(),
                    Some(actor(name)),
                    target("reply"),
                    Timestamp::new(10),
                ),
                ActivityEvent::new(
                    Approved(ready()),
                    pull.reference().clone(),
                    pull.title().into(),
                    Some(actor(name)),
                    pull.target().clone(),
                    Timestamp::new(20),
                ),
            ]
        } else {
            vec![]
        };
        assert_eq!(result.events, expected, "{author} {name}");
    }
}

#[test]
fn readiness_changes_while_approved() {
    use Blocker::*;
    let pull = pr("app", "me");
    let checks = |name: &str| {
        FailedChecks(
            grn_domain::merge_readiness::FailedChecks::new(
                vec![name, "second"]
                    .into_iter()
                    .map(|n| FailedCheck::new(n.into(), target(n)).unwrap())
                    .collect(),
            )
            .unwrap(),
        )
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
            result.events,
            expected
                .map(|(kind, link)| ActivityEvent::new(
                    kind,
                    pull.reference().clone(),
                    pull.title().into(),
                    None,
                    link,
                    Timestamp::new(NOW)
                ))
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
                .events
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
        .with_reviews(vec![], vec![review("ken", ReviewVerdict::Approved)]);
    let current = [
        item(&quiet, Some(Review)),
        item(&app, Some(Review)),
        item(&mine, Some(Respond)),
    ];
    let times = BTreeMap::from([
        (quiet.reference().clone(), Timestamp::new(NOW)),
        (app.reference().clone(), Timestamp::new(NOW)),
        (mine.reference().clone(), Timestamp::new(20)),
    ]);
    for (previous, count) in [(None, 2), (Some(100_000), 3), (Some(i64::MIN), 3)] {
        let result = sync(previous.map(|t| (&[][..], t)), &current);
        assert!(result.events.is_empty());
        assert_eq!(
            result.summary.as_ref().map(AbsenceSummary::event_count),
            Some(count)
        );
        assert_eq!(
            result.event_times,
            if previous.is_some() {
                times.clone()
            } else {
                BTreeMap::new()
            }
        );
    }
    for previous in [None, Some((&[][..], 0))] {
        let result = sync(previous, &current[..1]);
        assert!(result.events.is_empty());
        assert_eq!(result.summary, None);
        assert_eq!(result.event_times.len(), usize::from(previous.is_some()));
    }
    for fetched in [100_001, NOW + 1] {
        let result = sync(
            Some((&[item(&pr("other", "ken"), Some(Review))], fetched)),
            &current,
        );
        assert_eq!(result.summary, None);
        assert_eq!(result.event_times, times);
        assert_eq!(
            result.events,
            [
                ActivityEvent::new(
                    Replied(1),
                    mine.reference().clone(),
                    mine.title().into(),
                    Some(actor("ken")),
                    target("reply"),
                    Timestamp::new(10)
                ),
                ActivityEvent::new(
                    Approved(ready()),
                    mine.reference().clone(),
                    mine.title().into(),
                    Some(actor("ken")),
                    mine.target().clone(),
                    Timestamp::new(20)
                ),
                request(&quiet),
                request(&app),
            ]
        );
    }
}
