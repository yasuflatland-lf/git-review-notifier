mod strategies;

use grn_domain::{
    attention::{
        Attention,
        AttentionCategory::{Approved, Respond, Review, TeamRequest},
        Counted, Muted, MutedRepositories, classify, count, standing_approvals,
        unanswered_activity,
    },
    identity::{
        Account, Actor, ActorKind, Host, KnownBots, Login, PullRequestRef, RepositoryName, Viewer,
    },
    merge_readiness::{Blocker, Blockers, MergeReadiness, WaitReason, WaitReasons},
    open_target::OpenTarget,
    pull_request::{
        CheckRollup, Comment, CommentId, ConflictState, MergeInputs, MergeState,
        PullRequestSnapshot, ReviewId, ReviewOpinion,
        ReviewRequestTarget::{Me, Team},
        ReviewVerdict,
        ReviewVerdict::{Approved as Approve, ChangesRequested},
    },
    time::Timestamp,
};
use proptest::prelude::*;

fn host() -> Host {
    Host::new("github.com").unwrap()
}
fn login(name: &str) -> Login {
    Login::new(name).unwrap()
}
fn viewer() -> Viewer {
    Viewer::new(Account::new(host(), login("me")))
}
fn actor(name: &str) -> Actor {
    let kind = if name.ends_with("[bot]") {
        ActorKind::Bot
    } else {
        ActorKind::Human
    };
    Actor::new(login(name), kind, String::new())
}
fn target() -> OpenTarget {
    OpenTarget::new("https://github.com/org/repo/pull/1", &host()).unwrap()
}
fn repository() -> RepositoryName {
    RepositoryName::new("org".into(), "repo".into()).unwrap()
}
fn request(author: &str, draft: bool) -> PullRequestSnapshot {
    PullRequestSnapshot::new(
        PullRequestRef::new(host(), repository(), 1).unwrap(),
        "Fix".into(),
        target(),
        actor(author),
        draft,
        Timestamp::new(10),
        MergeInputs::new(
            ConflictState::Mergeable,
            MergeState::Clean,
            None,
            CheckRollup::None,
        ),
    )
}
fn mine() -> PullRequestSnapshot {
    request("me", false)
}
fn comment(name: &str, time: i64) -> Comment {
    Comment::new(
        CommentId::new(format!("{name}{time}")),
        actor(name),
        Timestamp::new(time),
        String::new(),
        target(),
    )
}
fn opinion(name: &str, time: i64, verdict: ReviewVerdict) -> ReviewOpinion {
    ReviewOpinion::new(
        ReviewId::new(format!("{name}{time}")),
        actor(name),
        verdict,
        Timestamp::new(time),
        target(),
    )
}

#[test]
fn categories_and_counting() {
    let ready = MergeReadiness::Ready {
        non_required_check_failed: false,
    };
    let blocked = MergeReadiness::Blocked(Blockers::new(vec![Blocker::Conflict]).unwrap());
    let waiting =
        MergeReadiness::Waiting(WaitReasons::new(vec![WaitReason::ChecksRunning]).unwrap());
    let bots = KnownBots::new(vec![(login("off[bot]"), false), (login("on[bot]"), true)]).unwrap();
    let muted = MutedRepositories::new(vec![(host(), repository())]).unwrap();
    let elsewhere = MutedRepositories::new(vec![(
        host(),
        RepositoryName::new("org".into(), "other".into()).unwrap(),
    )])
    .unwrap();
    let normal = MutedRepositories::default();
    let approved = || mine().with_reviews(vec![], vec![opinion("a", 1, Approve)]);
    let thread = |name| mine().with_comments(vec![comment(name, 2)], vec![]);
    let changes = |name| mine().with_reviews(vec![], vec![opinion(name, 2, ChangesRequested)]);
    let pushed = Some(Timestamp::new(2));
    let respond = Some((Respond, true));
    let cases = [
        ("nothing pending", mine(), &ready, &normal, None),
        ("unresolved thread", thread("a"), &ready, &normal, respond),
        (
            "push clears thread",
            thread("a").with_latest_viewer_push(Some(Timestamp::new(3))),
            &ready,
            &normal,
            None,
        ),
        (
            "thread at push",
            thread("a").with_latest_viewer_push(pushed),
            &ready,
            &normal,
            None,
        ),
        (
            "reply answers only its thread",
            mine()
                .with_comments(
                    vec![comment("me", 5)],
                    vec![comment("me", 3), comment("a", 4)],
                )
                .with_latest_viewer_push(pushed),
            &ready,
            &normal,
            respond,
        ),
        ("viewer ends thread", thread("me"), &ready, &normal, None),
        (
            "latest top-level reply",
            mine().with_comments(
                vec![],
                vec![comment("me", 4), comment("a", 3), comment("me", 1)],
            ),
            &ready,
            &normal,
            None,
        ),
        (
            "comment at reply",
            mine().with_comments(vec![], vec![comment("me", 3), comment("a", 3)]),
            &ready,
            &normal,
            None,
        ),
        (
            "comment at push",
            mine()
                .with_comments(vec![], vec![comment("a", 2)])
                .with_latest_viewer_push(pushed),
            &ready,
            &normal,
            None,
        ),
        ("changes requested", changes("a"), &ready, &normal, respond),
        (
            "top-level reply keeps change request",
            changes("a").with_comments(vec![], vec![comment("me", 3)]),
            &ready,
            &normal,
            respond,
        ),
        (
            "changes at push",
            changes("a").with_latest_viewer_push(pushed),
            &ready,
            &normal,
            None,
        ),
        (
            "approval superseded before push",
            mine()
                .with_reviews(
                    vec![],
                    vec![opinion("a", 1, Approve), opinion("a", 2, ChangesRequested)],
                )
                .with_latest_viewer_push(pushed),
            &ready,
            &normal,
            None,
        ),
        (
            "activity before approval category",
            approved().with_comments(vec![comment("b", 3)], vec![]),
            &waiting,
            &normal,
            respond,
        ),
        (
            "approved ready",
            approved(),
            &ready,
            &normal,
            Some((Approved, true)),
        ),
        (
            "approval survives a later push",
            approved().with_latest_viewer_push(pushed),
            &ready,
            &normal,
            Some((Approved, true)),
        ),
        (
            "approved blocked",
            approved(),
            &blocked,
            &normal,
            Some((Approved, true)),
        ),
        (
            "approved waiting",
            approved(),
            &waiting,
            &normal,
            Some((Approved, false)),
        ),
        (
            "named and team",
            request("a", false).with_reviews(vec![Team, Me], vec![]),
            &ready,
            &normal,
            Some((Review, true)),
        ),
        (
            "team only",
            request("a", false).with_reviews(vec![Team], vec![]),
            &ready,
            &normal,
            Some((TeamRequest, false)),
        ),
        (
            "no named request",
            request("a", false).with_reviews(vec![], vec![opinion("b", 1, Approve)]),
            &ready,
            &normal,
            Some((TeamRequest, false)),
        ),
        (
            "own draft",
            request("me", true).with_comments(vec![comment("a", 2)], vec![]),
            &ready,
            &normal,
            respond,
        ),
        (
            "draft by bot",
            request("off[bot]", true).with_reviews(vec![Me], vec![]),
            &waiting,
            &normal,
            Some((Review, true)),
        ),
        ("muted", thread("a"), &ready, &muted, Some((Respond, false))),
        (
            "other repository muted",
            thread("a"),
            &ready,
            &elsewhere,
            respond,
        ),
        (
            "muted review",
            request("a", false).with_reviews(vec![Me], vec![]),
            &ready,
            &muted,
            Some((Review, false)),
        ),
        (
            "muted approved",
            approved(),
            &ready,
            &muted,
            Some((Approved, false)),
        ),
        ("unknown bot", thread("new[bot]"), &ready, &normal, None),
        ("bot off", thread("off[bot]"), &ready, &normal, None),
        ("bot on", thread("on[bot]"), &ready, &normal, respond),
        ("bot review off", changes("off[bot]"), &ready, &normal, None),
        (
            "bot review on",
            changes("on[bot]"),
            &ready,
            &normal,
            respond,
        ),
    ];
    for (name, pr, readiness, muted, expected) in cases {
        let actual =
            classify(&pr, &viewer(), &bots, muted, readiness).map(|a| (a.category(), a.counted()));
        assert_eq!(actual, expected, "{name}");
    }
}

#[test]
fn unanswered_groups_by_login_and_orders_comments_across_sources() {
    let pr = mine()
        .with_reviews(
            vec![],
            vec![
                opinion("a", 4, ChangesRequested),
                opinion("c", 5, ChangesRequested),
            ],
        )
        .with_comments(
            vec![comment("b", 4), comment("a", 6), comment("a", 2)],
            vec![comment("me", 3), comment("a", 5)],
        )
        .with_latest_viewer_push(Some(Timestamp::new(1)));
    let entries = unanswered_activity(&pr, &viewer(), &KnownBots::default());
    let [a, b, c] = entries.as_slice() else {
        panic!("expected one entry per login")
    };
    assert_eq!(a.by, &actor("a"));
    assert_eq!(
        a.comments,
        [&comment("a", 2), &comment("a", 5), &comment("a", 6)]
    );
    assert_eq!(a.change_request, Some(&pr.opinions()[0]));
    assert_eq!(b.by, &actor("b"));
    assert_eq!(b.comments, [&comment("b", 4)]);
    assert_eq!(b.change_request, None);
    assert_eq!(c.by, &actor("c"));
    assert_eq!(c.change_request, Some(&pr.opinions()[1]));
    assert!(c.comments.is_empty());
}

#[test]
fn other_authors_have_no_unanswered_activity_for_the_viewer() {
    let pr = request("a", false).with_comments(vec![comment("b", 2)], vec![]);
    assert!(unanswered_activity(&pr, &viewer(), &KnownBots::default()).is_empty());
}

#[test]
fn only_the_latest_opinion_per_reviewer_applies_regardless_of_input_order() {
    let pr = mine().with_reviews(
        vec![],
        vec![
            opinion("a", 3, Approve),
            opinion("a", 1, ChangesRequested),
            opinion("b", 1, Approve),
            opinion("b", 2, ChangesRequested),
            opinion("new[bot]", 2, Approve),
            opinion("on[bot]", 3, Approve),
        ],
    );
    let bots = KnownBots::new(vec![(login("on[bot]"), true)]).unwrap();
    assert_eq!(
        standing_approvals(&pr, &bots),
        [&pr.opinions()[0], &pr.opinions()[5]]
    );
    let entries = unanswered_activity(&pr, &viewer(), &bots);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].change_request, Some(&pr.opinions()[3]));
}

#[test]
fn same_time_opinions_do_not_depend_on_input_order() {
    let approval = opinion("a", 5, Approve);
    let change = opinion("a", 5, ChangesRequested);
    let bots = KnownBots::default();
    let check = |opinions| {
        let pr = mine().with_reviews(vec![], opinions);
        let entries = unanswered_activity(&pr, &viewer(), &bots);
        assert!(standing_approvals(&pr, &bots).is_empty());
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].change_request, Some(&change));
    };
    check(vec![change.clone(), approval.clone()]);
    check(vec![approval, change.clone()]);
}

#[test]
fn badge_counts_each_counted_request_once() {
    assert_eq!(count([]).count(), 0);
    let rows = [
        Attention::new(Respond, Counted::Yes, Muted::No).unwrap(),
        Attention::new(Respond, Counted::Yes, Muted::No).unwrap(),
        Attention::new(Review, Counted::Yes, Muted::No).unwrap(),
        Attention::new(Approved, Counted::Yes, Muted::No).unwrap(),
        Attention::new(Approved, Counted::No, Muted::No).unwrap(),
        Attention::new(Review, Counted::No, Muted::Yes).unwrap(),
        Attention::new(TeamRequest, Counted::No, Muted::No).unwrap(),
    ];
    assert_eq!(count(&rows).count(), 4);
}

fn generated_request() -> impl Strategy<Value = PullRequestSnapshot> {
    strategies::pull_request_ref().prop_flat_map(strategies::pull_request)
}

fn often_mine() -> impl Strategy<Value = PullRequestSnapshot> {
    prop_oneof![
        generated_request(),
        generated_request().prop_filter("viewer is the author", |pr| {
            pr.author().login() == strategies::viewer().account().login()
        }),
    ]
}

fn shuffled_request() -> impl Strategy<Value = (PullRequestSnapshot, PullRequestSnapshot)> {
    let tied = often_mine()
        .prop_filter("conflicting opinions from one reviewer", |pr| {
            pr.opinions().windows(2).any(|pair| {
                pair[0].reviewer() == pair[1].reviewer() && pair[0].verdict() != pair[1].verdict()
            })
        })
        .prop_map(|pr| {
            let opinions = pr
                .opinions()
                .iter()
                .map(|o| {
                    ReviewOpinion::new(
                        o.id().clone(),
                        o.reviewer().clone(),
                        o.verdict(),
                        pr.updated_at(),
                        o.target().clone(),
                    )
                })
                .collect();
            let requests = pr.review_requests().to_vec();
            pr.with_reviews(requests, opinions)
        });
    prop_oneof![often_mine(), tied].prop_flat_map(|pr| {
        (
            Just(pr.opinions().to_vec()).prop_shuffle(),
            Just(pr.unresolved_thread_comments().to_vec()).prop_shuffle(),
            Just(pr.top_level_comments().to_vec()).prop_shuffle(),
        )
            .prop_map(move |(opinions, threads, top)| {
                let shuffled = pr
                    .clone()
                    .with_reviews(pr.review_requests().to_vec(), opinions)
                    .with_comments(threads, top);
                (pr.clone(), shuffled)
            })
    })
}

proptest! {
    #![proptest_config(strategies::config())]

    #[test]
    fn muting_changes_only_the_count(
        pr in generated_request(), bots in strategies::known_bots(), readiness in strategies::readiness(),
    ) {
        let viewer = strategies::viewer();
        let reference = pr.reference();
        let muted = MutedRepositories::new(vec![(reference.host().clone(), reference.repository().clone())]).unwrap();
        let normal = classify(&pr, &viewer, &bots, &MutedRepositories::default(), &readiness);
        let quiet = classify(&pr, &viewer, &bots, &muted, &readiness);
        prop_assert_eq!(quiet.as_ref().map(Attention::category), normal.as_ref().map(Attention::category));
        prop_assert!(!quiet.as_ref().is_some_and(Attention::counted));
    }

    #[test]
    fn team_requests_are_never_counted(
        pr in generated_request(), bots in strategies::known_bots(),
        muted in strategies::muted(), readiness in strategies::readiness(),
    ) {
        if let Some(result) = classify(&pr, &strategies::viewer(), &bots, &muted, &readiness)
            && result.category() == TeamRequest
        {
            prop_assert!(!result.counted());
        }
    }

    #[test]
    fn a_later_push_never_adds_a_reply(
        pr in often_mine(), bots in strategies::known_bots(), muted in strategies::muted(),
        readiness in strategies::readiness(), delta in 1i64..=1_000_001,
    ) {
        let responds = |pr: &PullRequestSnapshot| classify(pr, &strategies::viewer(), &bots, &muted, &readiness)
            .is_some_and(|a| a.category() == Respond);
        prop_assume!(!responds(&pr));
        let later = Timestamp::new(pr.latest_viewer_push().map_or(-1, |time| time.millis()) + delta);
        prop_assert!(!responds(&pr.with_latest_viewer_push(Some(later))));
    }

    #[test]
    fn classify_ignores_the_order_of_opinions_and_comments(
        (pr, shuffled) in shuffled_request(), bots in strategies::known_bots(),
        muted in strategies::muted(), readiness in strategies::readiness(),
    ) {
        let viewer = strategies::viewer();
        let result = |pr| classify(pr, &viewer, &bots, &muted, &readiness);
        prop_assert_eq!(result(&pr), result(&shuffled));
    }
}
