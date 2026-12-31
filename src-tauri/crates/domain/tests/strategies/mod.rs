use grn_domain::{
    activity::Evaluated,
    attention::{MutedRepositories, classify},
    identity::{
        Account, Actor, ActorKind, Host, KnownBots, Login, PullRequestRef, RepositoryName, Viewer,
    },
    merge_readiness::{Blocker, Blockers, MergeReadiness, WaitReason, WaitReasons},
    open_target::OpenTarget,
    pull_request::{
        CheckRollup, Comment, CommentId, ConflictState, FailedCheck, FailedChecks, MergeInputs,
        MergeState, PullRequestSnapshot, ReviewId, ReviewOpinion, ReviewRequestTarget,
        ReviewThread, ReviewVerdict, Snapshot, ViewerTookPart,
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

fn comments(prefix: &'static str) -> impl Strategy<Value = Vec<Comment>> {
    vec((actor(), timestamp()), 0..=3).prop_map(move |entries| {
        entries
            .into_iter()
            .enumerate()
            .map(|(i, (author, time))| {
                let id = format!("{prefix}-{i}");
                Comment::new(
                    CommentId::new(id.clone()),
                    author,
                    time,
                    String::new(),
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
    vec((actor(), verdict, timestamp()), 0..=3).prop_map(|entries| {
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
    (
        actor(),
        select(vec!["P-1 x", "P-1 y", "P-2 z", "Fix login"]),
        any::<bool>(),
        timestamp(),
        subsequence(
            vec![ReviewRequestTarget::Me, ReviewRequestTarget::Team],
            0..=2,
        ),
        opinions(),
        comments("thread"),
        comments("top"),
        proptest::option::of(timestamp()),
    )
        .prop_map(
            move |(author, title, draft, updated, requests, opinions, threads, top, push)| {
                let seen_comments = threads.iter().chain(&top).map(|c| c.id().clone()).collect();
                let seen_reviews = opinions.iter().map(|r| r.id().clone()).collect();
                PullRequestSnapshot::new(
                    reference.clone(),
                    title.into(),
                    url.clone(),
                    author,
                    draft,
                    updated,
                    MergeInputs::new(
                        ConflictState::Mergeable,
                        MergeState::Clean,
                        None,
                        CheckRollup::None,
                    ),
                )
                .with_reviews(requests, opinions)
                .with_comments(
                    threads
                        .into_iter()
                        .map(|c| ReviewThread::new(c, ViewerTookPart::No))
                        .collect(),
                    top,
                )
                .with_latest_viewer_push(push)
                .with_seen_ids(seen_comments, seen_reviews)
            },
        )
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
