use grn_domain::{
    activity::Evaluated,
    attention::{MutedRepositories, classify},
    departure::{Departure, DepartureOutcome},
    identity::{
        Account, Actor, ActorKind, Host, KnownBots, Login, PullRequestRef, RepositoryName, Viewer,
    },
    merge_readiness::{self, Blocker, Blockers, MergeReadiness, WaitReason, WaitReasons},
    open_target::OpenTarget,
    pull_request::{
        CheckRollup, Comment, CommentId, ConflictState, Excerpt, FailedCheck, FailedChecks,
        MergeInputs, MergeState, PullRequestSnapshot, ReviewDecision, ReviewId, ReviewOpinion,
        ReviewRequestTarget, ReviewThread, ReviewVerdict, Snapshot, ViewerTookPart,
    },
    time::Timestamp,
};
use proptest::{
    collection::{btree_set, vec},
    prelude::*,
    sample::{select, subsequence},
};

pub fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: None,
        ..ProptestConfig::default()
    }
}

pub fn text() -> impl Strategy<Value = String> {
    "[aB1 \t/#éİσς日]{0,12}"
}

pub fn word() -> impl Strategy<Value = String> {
    "[aB1/#éİσς日]{1,4}"
}

pub fn host() -> Host {
    Host::new("github.com").unwrap()
}

pub fn login() -> impl Strategy<Value = Login> {
    select(vec!["mika", "ken", "sora", "ci[bot]"]).prop_map(|name| Login::new(name).unwrap())
}

const OWNERS: [&str; 2] = ["acme", "Acme"];
const NAMES: [&str; 3] = ["api", "web", "docs"];

pub fn repository_name() -> impl Strategy<Value = RepositoryName> {
    (select(OWNERS.to_vec()), select(NAMES.to_vec()))
        .prop_map(|(owner, name)| RepositoryName::new(owner.into(), name.into()).unwrap())
}

pub fn pull_request_ref() -> impl Strategy<Value = PullRequestRef> {
    (repository_name(), 1u32..=6)
        .prop_map(|(repo, number)| PullRequestRef::new(host(), repo, number).unwrap())
}

pub fn timestamp() -> impl Strategy<Value = Timestamp> {
    (0i64..=1_000_000).prop_map(Timestamp::new)
}

pub fn viewer() -> Viewer {
    Viewer::new(Account::new(host(), Login::new("mika").unwrap()))
}

pub fn actor() -> impl Strategy<Value = Actor> {
    login().prop_map(|login| {
        let kind = if login.as_str() == "ci[bot]" {
            ActorKind::Bot
        } else {
            ActorKind::Human
        };
        Actor::new(login, kind, String::new())
    })
}

pub fn known_bots() -> impl Strategy<Value = KnownBots> {
    proptest::option::of(any::<bool>()).prop_map(|treatment| {
        let bots = treatment
            .into_iter()
            .map(|on| (Login::new("ci[bot]").unwrap(), on));
        KnownBots::new(bots.collect()).unwrap()
    })
}

pub fn muted() -> impl Strategy<Value = MutedRepositories> {
    let repositories: Vec<_> = OWNERS
        .into_iter()
        .flat_map(|owner| {
            NAMES.map(|name| {
                (
                    host(),
                    RepositoryName::new(owner.into(), name.into()).unwrap(),
                )
            })
        })
        .collect();
    subsequence(repositories, 0..=6).prop_map(|entries| MutedRepositories::new(entries).unwrap())
}

fn generated_target(path: &str) -> OpenTarget {
    OpenTarget::new(&format!("https://github.com/{path}"), &host()).unwrap()
}

pub fn readiness() -> impl Strategy<Value = MergeReadiness> {
    let check =
        FailedCheck::new("lint".into(), generated_target("acme/api/actions/runs/1")).unwrap();
    let blockers = vec![
        Blocker::Conflict,
        Blocker::FailedChecks(FailedChecks::new(vec![check]).unwrap()),
        Blocker::BehindBase,
    ];
    let reasons = vec![
        WaitReason::MoreApprovalsNeeded,
        WaitReason::ChecksRunning,
        WaitReason::Draft,
        WaitReason::Computing,
        WaitReason::Unknown,
    ];
    prop_oneof![
        any::<bool>().prop_map(|non_required_check_failed| MergeReadiness::Ready {
            non_required_check_failed
        }),
        subsequence(blockers, 1..=3)
            .prop_map(|items| MergeReadiness::Blocked(Blockers::new(items).unwrap())),
        subsequence(reasons, 1..=2)
            .prop_map(|items| MergeReadiness::Waiting(WaitReasons::new(items).unwrap())),
    ]
}

/// 0 to 12 milliseconds, so generated times collide often.
pub fn event_time() -> impl Strategy<Value = Timestamp> {
    (0i64..=12).prop_map(Timestamp::new)
}

/// None, passing, pending, or failing with one or two checks named "check0" and "check1".
pub fn check_rollup() -> impl Strategy<Value = CheckRollup> {
    prop_oneof![
        Just(CheckRollup::None),
        Just(CheckRollup::Passing),
        Just(CheckRollup::Pending),
        (1..=2).prop_map(|count| {
            let checks = (0..count)
                .map(|i| {
                    FailedCheck::new(
                        format!("check{i}"),
                        generated_target(&format!("checks/{i}")),
                    )
                    .unwrap()
                })
                .collect();
            CheckRollup::Failing(FailedChecks::new(checks).unwrap())
        }),
    ]
}

/// Every `ConflictState`, every `MergeState`, no review decision or any `ReviewDecision`, and `check_rollup()`.
pub fn merge_inputs() -> impl Strategy<Value = MergeInputs> {
    use MergeState::*;
    let conflict = select(vec![
        ConflictState::Mergeable,
        ConflictState::Conflicting,
        ConflictState::Unknown,
    ]);
    let state = select(vec![
        Clean, HasHooks, Unstable, Blocked, Behind, Dirty, Draft, Unknown,
    ]);
    let decision = proptest::option::of(select(vec![
        ReviewDecision::Approved,
        ReviewDecision::ChangesRequested,
        ReviewDecision::ReviewRequired,
    ]));
    (conflict, state, decision, check_rollup()).prop_map(|(conflict, state, decision, checks)| {
        MergeInputs::new(conflict, state, decision, checks)
    })
}

fn comments(prefix: &'static str) -> impl Strategy<Value = Vec<Comment>> {
    vec((actor(), event_time()), 0..=3).prop_map(move |entries| {
        entries
            .into_iter()
            .enumerate()
            .map(|(i, (author, time))| {
                let id = format!("{prefix}-{i}");
                Comment::new(
                    CommentId::new(id.clone()),
                    author,
                    time,
                    Excerpt::new(""),
                    generated_target(&id),
                )
            })
            .collect()
    })
}

fn opinions() -> impl Strategy<Value = Vec<ReviewOpinion>> {
    let verdict = select(vec![
        ReviewVerdict::Approved,
        ReviewVerdict::ChangesRequested,
    ]);
    vec((actor(), verdict, event_time()), 0..=3).prop_map(|entries| {
        entries
            .into_iter()
            .enumerate()
            .map(|(i, (reviewer, verdict, time))| {
                let id = format!("review-{i}");
                ReviewOpinion::new(
                    ReviewId::new(id.clone()),
                    reviewer,
                    verdict,
                    time,
                    generated_target(&id),
                )
            })
            .collect()
    })
}

pub fn pull_request(reference: PullRequestRef) -> impl Strategy<Value = PullRequestSnapshot> {
    let repo = reference.repository();
    let url = generated_target(&format!(
        "{}/{}/pull/{}",
        repo.owner(),
        repo.name(),
        reference.number()
    ));
    let threads = comments("thread").prop_flat_map(|comments| {
        let participation = vec(any::<bool>(), comments.len());
        (Just(comments), participation)
    });
    (
        actor(),
        select(vec![
            "P-1 1/3 a",
            "P-1 2/3 b",
            "P-1 c",
            "P-2 1/2 z",
            "Fix login",
            "P-1 5/3 q",
            "P-1 2/3 dup",
        ]),
        any::<bool>(),
        event_time(),
        merge_inputs(),
        subsequence(
            vec![ReviewRequestTarget::Me, ReviewRequestTarget::Team],
            0..=2,
        ),
        opinions(),
        threads,
        comments("top"),
        proptest::option::of(event_time()),
        proptest::option::of(event_time()),
    )
        .prop_map(
            move |(
                author,
                title,
                draft,
                updated,
                inputs,
                requests,
                opinions,
                (threads, participation),
                top,
                push,
                review,
            )| {
                let seen_comments = threads.iter().chain(&top).map(|c| c.id().clone()).collect();
                let seen_reviews = opinions.iter().map(|r| r.id().clone()).collect();
                PullRequestSnapshot::new(
                    reference.clone(),
                    title.into(),
                    url.clone(),
                    author,
                    draft,
                    updated,
                    inputs,
                )
                .with_reviews(requests, opinions)
                .with_comments(
                    threads
                        .into_iter()
                        .zip(participation)
                        .map(|(c, took_part)| ReviewThread::new(c, ViewerTookPart::from(took_part)))
                        .collect(),
                    top,
                )
                .with_latest_viewer_push(push)
                .with_viewer_latest_review(review)
                .with_seen_ids(seen_comments, seen_reviews)
            },
        )
        // Unboxed nested strategy values overflow the default test thread stack in debug builds.
        .boxed()
}

/// A pull request written by `viewer()`.
pub fn my_pull_request() -> impl Strategy<Value = PullRequestSnapshot> {
    pull_request_ref()
        .prop_flat_map(pull_request)
        .prop_filter("viewer is the author", |pr| {
            pr.author().login() == viewer().account().login()
        })
}

pub fn snapshot() -> impl Strategy<Value = Snapshot> {
    let requests = btree_set(pull_request_ref(), 0..=4)
        .prop_flat_map(|refs| refs.into_iter().map(pull_request).collect::<Vec<_>>());
    (timestamp(), requests)
        .prop_map(|(time, requests)| Snapshot::new(time, viewer(), requests).unwrap())
}

pub(super) fn evaluated<'a>(
    snapshot: &'a Snapshot,
    bots: &KnownBots,
    muted: &MutedRepositories,
    readiness: &[MergeReadiness],
) -> Vec<Evaluated<'a>> {
    snapshot
        .pull_requests()
        .values()
        .enumerate()
        .map(|(i, pr)| {
            let readiness = readiness[i].clone();
            Evaluated {
                pull_request: pr,
                attention: classify(pr, snapshot.viewer(), bots, muted, &readiness),
                readiness,
            }
        })
        .collect()
}

pub const SYNC_TIME: i64 = 1_000_000;

#[derive(Clone, Debug)]
pub struct SyncPair {
    pub previous: Snapshot,
    pub current: Snapshot,
    pub departures: Vec<Departure>,
}

pub fn sync_pair() -> impl Strategy<Value = SyncPair> {
    btree_set(pull_request_ref(), 1..=4)
        .prop_flat_map(|refs| {
            refs.into_iter()
                .map(|reference| {
                    (
                        proptest::option::of(pull_request(reference.clone())),
                        proptest::option::of(pull_request(reference.clone())),
                        Just(reference),
                        select(vec![DepartureOutcome::Merged, DepartureOutcome::Closed]),
                        proptest::option::of(actor()),
                        any::<bool>(),
                    )
                })
                .collect::<Vec<_>>()
        })
        .prop_map(|entries| {
            let mut previous = Vec::new();
            let mut current = Vec::new();
            let mut departures = Vec::new();
            for (old, new, reference, outcome, by, departed) in entries {
                previous.extend(old);
                if let Some(pr) = new {
                    current.push(pr);
                } else if departed {
                    departures.push(Departure::new(reference, outcome, by));
                }
            }
            SyncPair {
                previous: Snapshot::new(Timestamp::new(SYNC_TIME - 60_000), viewer(), previous)
                    .unwrap(),
                current: Snapshot::new(Timestamp::new(SYNC_TIME), viewer(), current).unwrap(),
                departures,
            }
        })
}

/// Evaluates each pull request with `merge_readiness::evaluate` and classifies it with the result.
/// The previous readiness of a pull request is the one `previous` holds for the same reference.
pub fn evaluated_from_inputs<'a>(
    snapshot: &'a Snapshot,
    previous: &[Evaluated<'_>],
    bots: &KnownBots,
    muted: &MutedRepositories,
) -> Vec<Evaluated<'a>> {
    snapshot
        .pull_requests()
        .values()
        .map(|pr| {
            let old = previous
                .iter()
                .find(|item| item.pull_request.reference() == pr.reference())
                .map(|item| &item.readiness);
            let readiness = merge_readiness::evaluate(pr.merge_inputs(), pr.draft(), old);
            Evaluated {
                pull_request: pr,
                attention: classify(pr, snapshot.viewer(), bots, muted, &readiness),
                readiness,
            }
        })
        .collect()
}
