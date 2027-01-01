use crate::fixtures::*;
use crate::strategies;

use pr_nudger_domain::{
    attention::{
        Attention,
        AttentionCategory::{Approved, Respond, Review, TeamRequest},
        Counted, Muted, MutedRepositories, classify, count, current_viewer_push,
        latest_viewer_push, retained_viewer_push, standing_approvals, unanswered_activity,
    },
    identity::KnownBots,
    merge_readiness::{Blocker, WaitReason},
    pull_request::{
        BranchCommit, CheckRollup, CommittedViaWeb, ConflictState, MergeCommit, MergeInputs,
        MergeState, PullRequestSnapshot, ReviewOpinion,
        ReviewRequestTarget::{Me, Team},
        ReviewVerdict::{Approved as Approve, ChangesRequested},
    },
    time::Timestamp,
};
use proptest::prelude::*;

fn draft_request(author: &str) -> PullRequestSnapshot {
    PullRequestSnapshot::new(
        reference("repo", 1),
        "Fix".into(),
        target("repo/pull/1"),
        actor(author),
        true,
        Timestamp::new(10),
        MergeInputs::new(
            ConflictState::Mergeable,
            MergeState::Clean,
            None,
            CheckRollup::None,
        ),
    )
}

#[test]
fn commits_that_count_as_the_viewers_latest_push() {
    let commit = |author: Option<&str>, committer: Option<&str>, web, merge, at| {
        BranchCommit::new(
            author.map(login),
            committer.map(login),
            CommittedViaWeb::from(web),
            MergeCommit::from(merge),
            Timestamp::new(at),
        )
    };
    let me = Some("me");
    let colleague = Some("kim");
    let mine = || commit(me, me, false, false, 1);
    let cases = [
        (
            "viewer authored and committed, one parent",
            "me",
            vec![mine()],
            Some(1),
        ),
        (
            "web commit, unlinked committer",
            "me",
            vec![commit(me, None, true, false, 2)],
            Some(2),
        ),
        (
            "colleague authored",
            "me",
            vec![commit(colleague, me, false, false, 1)],
            None,
        ),
        (
            "colleague committed",
            "me",
            vec![commit(me, colleague, false, false, 1)],
            None,
        ),
        (
            "unlinked committer outside the web",
            "me",
            vec![commit(me, None, false, false, 1)],
            None,
        ),
        (
            "two parents",
            "me",
            vec![commit(me, me, false, true, 1)],
            None,
        ),
        (
            "unlinked author",
            "me",
            vec![commit(None, me, false, false, 1)],
            None,
        ),
        ("another person's pull request", "kim", vec![mine()], None),
        (
            "later colleague commit and merge",
            "me",
            vec![
                mine(),
                commit(colleague, colleague, false, false, 2),
                commit(me, me, false, true, 3),
            ],
            Some(1),
        ),
        ("no commits", "me", vec![], None),
    ];
    for (case, author, commits, expected) in cases {
        assert_eq!(
            latest_viewer_push(&actor(author), &commits, &viewer("me"), Timestamp::new(5)),
            expected.map(Timestamp::new),
            "{case}"
        );
    }
}

#[test]
fn a_future_commit_does_not_answer_a_reply_after_a_rebase() {
    let viewer = viewer("me");
    let commits = [BranchCommit::new(
        Some(login("me")),
        Some(login("kim")),
        CommittedViaWeb::No,
        MergeCommit::No,
        Timestamp::new(4),
    )];
    for saved in [None, Some(Timestamp::new(6))] {
        let previous = pull_request("repo", 1, "me", "Fix", 3)
            .with_comments(vec![review_thread("first", "kim", 2, "")], vec![])
            .with_latest_viewer_push(saved);
        let current = pull_request("repo", 1, "me", "Fix", 5)
            .with_comments(vec![review_thread("reply", "kim", 5, "")], vec![]);
        let push = current_viewer_push(
            current.author(),
            &commits,
            &viewer,
            current.updated_at(),
            Some(&previous),
        );
        assert_eq!(push, None);
        let attention = classify(
            &current.with_latest_viewer_push(push),
            &viewer,
            &KnownBots::default(),
            &MutedRepositories::default(),
            &READY,
        );
        assert_eq!(attention.map(|a| a.category()), Some(Respond));
    }
}

#[test]
fn categories_and_counting() {
    let blocked = blocked(vec![Blocker::Conflict]);
    let waiting = waiting(vec![WaitReason::ChecksRunning]);
    let bots = KnownBots::new(vec![(login("off[bot]"), false), (login("on[bot]"), true)]).unwrap();
    let muted = MutedRepositories::new(vec![(host(), repository("repo"))]).unwrap();
    let elsewhere = MutedRepositories::new(vec![(host(), repository("other"))]).unwrap();
    let normal = MutedRepositories::default();
    let approved = || {
        pull_request("repo", 1, "me", "Fix", 10)
            .with_reviews(vec![], vec![opinion("a1", "a", 1, Approve)])
    };
    let thread = |name| {
        pull_request("repo", 1, "me", "Fix", 10).with_comments(
            vec![review_thread(&format!("{name}2"), name, 2, "")],
            vec![],
        )
    };
    let changes = |name| {
        pull_request("repo", 1, "me", "Fix", 10).with_reviews(
            vec![],
            vec![opinion(&format!("{name}2"), name, 2, ChangesRequested)],
        )
    };
    let pushed = Some(Timestamp::new(2));
    let respond = Some((Respond, true));
    let cases = [
        (
            "nothing pending",
            pull_request("repo", 1, "me", "Fix", 10),
            &READY,
            &normal,
            None,
        ),
        ("unresolved thread", thread("a"), &READY, &normal, respond),
        (
            "push clears thread",
            thread("a").with_latest_viewer_push(Some(Timestamp::new(3))),
            &READY,
            &normal,
            None,
        ),
        (
            "thread at push",
            thread("a").with_latest_viewer_push(pushed),
            &READY,
            &normal,
            None,
        ),
        (
            "reply answers only its thread",
            pull_request("repo", 1, "me", "Fix", 10)
                .with_comments(
                    vec![review_thread("me5", "me", 5, "")],
                    vec![comment("me3", "me", 3, ""), comment("a4", "a", 4, "")],
                )
                .with_latest_viewer_push(pushed),
            &READY,
            &normal,
            respond,
        ),
        ("viewer ends thread", thread("me"), &READY, &normal, None),
        (
            "latest top-level reply",
            pull_request("repo", 1, "me", "Fix", 10).with_comments(
                vec![],
                vec![
                    comment("me4", "me", 4, ""),
                    comment("a3", "a", 3, ""),
                    comment("me1", "me", 1, ""),
                ],
            ),
            &READY,
            &normal,
            None,
        ),
        (
            "comment at reply",
            pull_request("repo", 1, "me", "Fix", 10).with_comments(
                vec![],
                vec![comment("me3", "me", 3, ""), comment("a3", "a", 3, "")],
            ),
            &READY,
            &normal,
            None,
        ),
        (
            "comment at push",
            pull_request("repo", 1, "me", "Fix", 10)
                .with_comments(vec![], vec![comment("a2", "a", 2, "")])
                .with_latest_viewer_push(pushed),
            &READY,
            &normal,
            None,
        ),
        ("changes requested", changes("a"), &READY, &normal, respond),
        (
            "top-level reply answers change request",
            changes("a").with_comments(vec![], vec![comment("me3", "me", 3, "")]),
            &READY,
            &normal,
            None,
        ),
        (
            "changes at push",
            changes("a").with_latest_viewer_push(pushed),
            &READY,
            &normal,
            None,
        ),
        (
            "approval superseded before push",
            pull_request("repo", 1, "me", "Fix", 10)
                .with_reviews(
                    vec![],
                    vec![
                        opinion("a1", "a", 1, Approve),
                        opinion("a2", "a", 2, ChangesRequested),
                    ],
                )
                .with_latest_viewer_push(pushed),
            &READY,
            &normal,
            None,
        ),
        (
            "activity before approval category",
            approved().with_comments(vec![review_thread("b3", "b", 3, "")], vec![]),
            &waiting,
            &normal,
            respond,
        ),
        (
            "approved ready",
            approved(),
            &READY,
            &normal,
            Some((Approved, true)),
        ),
        (
            "approval survives a later push",
            approved().with_latest_viewer_push(pushed),
            &READY,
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
            pull_request("repo", 1, "a", "Fix", 10).with_reviews(vec![Team, Me], vec![]),
            &READY,
            &normal,
            Some((Review, true)),
        ),
        (
            "team only",
            pull_request("repo", 1, "a", "Fix", 10).with_reviews(vec![Team], vec![]),
            &READY,
            &normal,
            Some((TeamRequest, false)),
        ),
        (
            "no review requests",
            pull_request("repo", 1, "a", "Fix", 10)
                .with_reviews(vec![], vec![opinion("b1", "b", 1, Approve)]),
            &READY,
            &normal,
            None,
        ),
        (
            "own draft",
            draft_request("me").with_comments(vec![review_thread("a2", "a", 2, "")], vec![]),
            &READY,
            &normal,
            respond,
        ),
        (
            "draft by bot",
            draft_request("off[bot]").with_reviews(vec![Me], vec![]),
            &waiting,
            &normal,
            Some((Review, true)),
        ),
        ("muted", thread("a"), &READY, &muted, Some((Respond, false))),
        (
            "other repository muted",
            thread("a"),
            &READY,
            &elsewhere,
            respond,
        ),
        (
            "muted review",
            pull_request("repo", 1, "a", "Fix", 10).with_reviews(vec![Me], vec![]),
            &READY,
            &muted,
            Some((Review, false)),
        ),
        (
            "muted approved",
            approved(),
            &READY,
            &muted,
            Some((Approved, false)),
        ),
        ("unknown bot", thread("new[bot]"), &READY, &normal, None),
        ("bot off", thread("off[bot]"), &READY, &normal, None),
        ("bot on", thread("on[bot]"), &READY, &normal, respond),
        ("bot review off", changes("off[bot]"), &READY, &normal, None),
        (
            "bot review on",
            changes("on[bot]"),
            &READY,
            &normal,
            respond,
        ),
    ];
    for (name, pr, readiness, muted, expected) in cases {
        let actual = classify(&pr, &viewer("me"), &bots, muted, readiness)
            .map(|a| (a.category(), a.counted()));
        assert_eq!(actual, expected, "{name}");
    }
}

#[test]
fn answers_to_a_change_request() {
    let request = || opinion("a2", "a", 2, ChangesRequested);
    let pr = || pull_request("repo", 1, "me", "Fix", 10).with_reviews(vec![], vec![request()]);
    let later = || comment("me3", "me", 3, "");
    let cases = [
        ("no action", pr(), true, None),
        (
            "later top-level comment",
            pr().with_comments(vec![], vec![later()]),
            false,
            None,
        ),
        (
            "top-level comment at the same time",
            pr().with_comments(vec![], vec![comment("me2", "me", 2, "")]),
            false,
            None,
        ),
        (
            "earlier top-level comment",
            pr().with_comments(vec![], vec![comment("me1", "me", 1, "")]),
            true,
            None,
        ),
        (
            "later thread reply",
            pr().with_comments(vec![review_thread("me3", "me", 3, "")], vec![]),
            true,
            None,
        ),
        (
            "later push",
            pr().with_latest_viewer_push(Some(Timestamp::new(3))),
            false,
            None,
        ),
        (
            "later top-level comment with another reviewer's approval",
            pr().with_reviews(vec![], vec![request(), opinion("b1", "b", 1, Approve)])
                .with_comments(vec![], vec![later()]),
            false,
            Some(Approved),
        ),
    ];
    let viewer = viewer("me");
    let bots = KnownBots::default();
    for (name, pr, unanswered, category) in cases {
        let entries = unanswered_activity(&pr, &viewer, &bots);
        let actual = entries.iter().any(|entry| entry.change_request.is_some());
        assert_eq!(actual, unanswered, "{name}");
        if let Some(expected) = category {
            let attention = classify(&pr, &viewer, &bots, &MutedRepositories::default(), &READY);
            assert_eq!(attention.map(|a| a.category()), Some(expected), "{name}");
        }
    }
}

#[test]
fn unanswered_groups_by_login_and_orders_comments_across_sources() {
    let pr = pull_request("repo", 1, "me", "Fix", 10)
        .with_reviews(
            vec![],
            vec![
                opinion("a4", "a", 4, ChangesRequested),
                opinion("c5", "c", 5, ChangesRequested),
            ],
        )
        .with_comments(
            vec![
                review_thread("b4", "b", 4, ""),
                review_thread("a6", "a", 6, ""),
                review_thread("a2", "a", 2, ""),
            ],
            vec![comment("me3", "me", 3, ""), comment("a5", "a", 5, "")],
        )
        .with_latest_viewer_push(Some(Timestamp::new(1)));
    let entries = unanswered_activity(&pr, &viewer("me"), &KnownBots::default());
    let [a, b, c] = entries.as_slice() else {
        panic!("expected one entry per login")
    };
    assert_eq!(a.by, &actor("a"));
    assert_eq!(
        a.comments,
        [
            &comment("a2", "a", 2, ""),
            &comment("a5", "a", 5, ""),
            &comment("a6", "a", 6, "")
        ]
    );
    assert_eq!(a.change_request, Some(&pr.opinions()[0]));
    assert_eq!(b.by, &actor("b"));
    assert_eq!(b.comments, [&comment("b4", "b", 4, "")]);
    assert_eq!(b.change_request, None);
    assert_eq!(c.by, &actor("c"));
    assert_eq!(c.change_request, Some(&pr.opinions()[1]));
    assert!(c.comments.is_empty());
}

#[test]
fn other_authors_have_no_unanswered_activity_for_the_viewer() {
    let pr = pull_request("repo", 1, "a", "Fix", 10)
        .with_comments(vec![review_thread("b2", "b", 2, "")], vec![]);
    assert!(unanswered_activity(&pr, &viewer("me"), &KnownBots::default()).is_empty());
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
    prop_oneof![generated_request(), strategies::my_pull_request(),]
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
            Just(pr.unresolved_threads().to_vec()).prop_shuffle(),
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

/// 0 to 4 commits. Author and committer are each absent, "mika" or "ken".
/// The web and merge flags are any `bool`. The time is `strategies::event_time()`.
fn branch_commits() -> impl Strategy<Value = Vec<BranchCommit>> {
    let account = || prop::sample::select(vec![None, Some(login("mika")), Some(login("ken"))]);
    let commit = (
        account(),
        account(),
        any::<bool>(),
        any::<bool>(),
        strategies::event_time(),
    )
        .prop_map(|(author, committer, web, merge, at)| {
            BranchCommit::new(author, committer, web.into(), merge.into(), at)
        });
    prop::collection::vec(commit, 0..=4)
}

fn branch_commit() -> impl Strategy<Value = BranchCommit> {
    (
        proptest::option::of(strategies::login()),
        proptest::option::of(strategies::login()),
        any::<bool>(),
        any::<bool>(),
        strategies::timestamp(),
    )
        .prop_map(|(author, committer, web, merge, time)| {
            BranchCommit::new(
                author,
                committer,
                CommittedViaWeb::from(web),
                MergeCommit::from(merge),
                time,
            )
        })
}

proptest! {
    #![proptest_config(strategies::config())]

    #[test]
    fn a_retained_push_is_the_later_of_the_valid_saved_push_and_the_current_push(
        saved in prop::option::of(strategies::event_time()),
        current in prop::option::of(strategies::event_time()),
        old_updated in strategies::event_time(),
    ) {
        let old = pull_request("repo", 1, "mika", "Fix", old_updated.millis())
            .with_latest_viewer_push(saved);
        let valid = saved.filter(|push| *push <= old_updated);
        prop_assert_eq!(retained_viewer_push(Some(&old), current), valid.max(current));
        prop_assert_eq!(retained_viewer_push(None, current), current);
    }

    #[test]
    fn the_latest_opinion_per_reviewer_decides_approvals_and_change_requests(
        pr in strategies::my_pull_request(), bots in strategies::known_bots(),
    ) {
        let viewer = strategies::viewer();
        let push = pr.latest_viewer_push();
        let reply = pr.top_level_comments().iter()
            .filter(|comment| comment.author().login() == viewer.account().login())
            .map(|comment| comment.time()).max();
        let approvals = standing_approvals(&pr, &bots);
        let activity = unanswered_activity(&pr, &viewer, &bots);
        let reviewers: std::collections::BTreeMap<_, _> = pr.opinions().iter()
            .map(|o| (o.reviewer().login(), o.reviewer())).collect();

        for (login, reviewer) in reviewers {
            let latest = |verdict| pr.opinions().iter()
                .filter(|o| o.reviewer().login() == login && o.verdict() == verdict)
                .map(ReviewOpinion::time).max();
            let a = latest(Approve);
            let c = latest(ChangesRequested);
            let human = bots.treats_as_human(reviewer);
            let standing: Vec<_> = approvals.iter()
                .filter(|o| o.reviewer().login() == login)
                .map(|o| (o.verdict(), o.time())).collect();
            let expected = a.filter(|_| human && a > c).map(|time| (Approve, time));
            prop_assert_eq!(standing.as_slice(), expected.as_slice());

            let requests: Vec<_> = activity.iter()
                .filter(|entry| entry.by.login() == login)
                .filter_map(|entry| entry.change_request)
                .map(|o| (o.reviewer().login(), o.verdict(), o.time())).collect();
            let expected = c.filter(|_| human && c >= a && c > push && c > reply)
                .map(|time| (login, ChangesRequested, time));
            prop_assert_eq!(requests.as_slice(), expected.as_slice());
        }
    }

    #[test]
    fn a_qualifying_commit_moves_the_push_forward_up_to_the_update_time(
        mut commits in branch_commits(), updated in strategies::event_time(),
        at in strategies::event_time(), web in any::<bool>(),
    ) {
        let author = actor("mika");
        let viewer = strategies::viewer();
        let push = latest_viewer_push(&author, &commits, &viewer, updated);
        prop_assert!(push.is_none_or(|time| time <= updated));
        prop_assert_eq!(latest_viewer_push(&actor("ken"), &commits, &viewer, updated), None);
        let reversed: Vec<_> = commits.iter().rev().cloned().collect();
        prop_assert_eq!(latest_viewer_push(&author, &reversed, &viewer, updated), push);

        commits.push(BranchCommit::new(
            Some(login("mika")), (!web).then(|| login("mika")),
            CommittedViaWeb::from(web), MergeCommit::No, at,
        ));
        let expected = if at <= updated { push.max(Some(at)) } else { push };
        prop_assert_eq!(latest_viewer_push(&author, &commits, &viewer, updated), expected);
    }

    #[test]
    fn current_viewer_push_is_the_retained_latest_push(
        previous in generated_request(),
        commits in proptest::collection::vec(branch_commit(), 0..=3),
        updated_at in strategies::timestamp(),
    ) {
        let viewer = strategies::viewer();
        let author = previous.author();
        let latest = latest_viewer_push(author, &commits, &viewer, updated_at);
        prop_assert_eq!(
            current_viewer_push(author, &commits, &viewer, updated_at, Some(&previous)),
            retained_viewer_push(Some(&previous), latest),
        );
    }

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

#[test]
fn early_blockers_count_only_on_non_drafts_without_approval() {
    use MergeState::*;
    let failed = CheckRollup::Failing(check_failure());
    let normal = MutedRepositories::default();
    let muted = MutedRepositories::new(vec![(host(), repository("repo"))]).unwrap();
    let attention = |pr: &PullRequestSnapshot, repos| {
        let readiness = pr_nudger_domain::merge_readiness::evaluate(pr, None);
        classify(pr, &viewer("me"), &KnownBots::default(), repos, &readiness)
            .map(|a| (a.category(), a.counted()))
    };
    for state in [Unstable, Blocked, Clean, Behind, Unknown] {
        let pr = with_checks("me", false, state, failed.clone());
        assert_eq!(attention(&pr, &normal), Some((Respond, true)));
        assert_eq!(attention(&pr, &muted), Some((Respond, false)));
    }
    let draft = with_checks("me", true, Dirty, failed.clone());
    assert_eq!(attention(&draft, &normal), None);
    let behind = with_checks("me", false, Behind, CheckRollup::Passing);
    assert_eq!(attention(&behind, &normal), None);
    let conflict = with_checks("me", false, Dirty, CheckRollup::Passing);
    assert_eq!(attention(&conflict, &normal), Some((Respond, true)));
    let approved = with_checks("me", false, Unstable, failed)
        .with_reviews(vec![], vec![opinion("a1", "a", 1, Approve)]);
    assert_eq!(attention(&approved, &normal), Some((Approved, true)));
}

#[test]
fn follow_up_requires_a_waiting_reply_in_a_participating_thread() {
    use pr_nudger_domain::attention::{AttentionCategory::ReviewFollowUp, follow_up_replies};
    let viewer = viewer("me");
    let bots = KnownBots::new(vec![(login("on[bot]"), true), (login("off[bot]"), false)]).unwrap();
    let base = pull_request("repo", 1, "ken", "Fix", 10);
    let reply = |name| {
        base.clone()
            .with_comments(vec![participated_thread("reply", name, 5)], vec![])
    };
    let waiting = Some((ReviewFollowUp, false));
    for (pr, expected) in [
        (reply("ken"), waiting),
        (reply("ken").with_reviews(vec![Team], vec![]), waiting),
        (
            reply("ken").with_reviews(vec![Me], vec![]),
            Some((Review, true)),
        ),
        (
            reply("ken").with_viewer_latest_review(Some(Timestamp::new(4))),
            waiting,
        ),
        (
            reply("ken").with_viewer_latest_review(Some(Timestamp::new(5))),
            None,
        ),
        (
            reply("ken").with_viewer_latest_review(Some(Timestamp::new(6))),
            None,
        ),
        (reply("me"), None),
        (reply("on[bot]"), waiting),
        (reply("off[bot]"), None),
        (reply("ken").with_comments(vec![], vec![]), None),
        (
            base.clone()
                .with_comments(vec![review_thread("other", "ken", 5, "")], vec![]),
            None,
        ),
        (
            base.clone()
                .with_comments(vec![], vec![comment("top", "ken", 5, "")]),
            None,
        ),
        (base.clone(), None),
    ] {
        assert_eq!(
            classify(&pr, &viewer, &bots, &MutedRepositories::default(), &READY)
                .map(|a| (a.category(), a.counted())),
            expected,
            "{pr:?}"
        );
    }
    let own = pull_request("repo", 1, "me", "Fix", 10)
        .with_comments(vec![participated_thread("reply", "ken", 5)], vec![]);
    assert!(follow_up_replies(&own, &viewer, &bots).is_empty());
}
