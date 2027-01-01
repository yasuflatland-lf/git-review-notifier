use super::*;
use pr_nudger_domain::{
    attention::MutedRepositories,
    identity::KnownBots,
    settings::{CollapseState, SettingsParts},
};
use proptest::{
    collection::{btree_map, btree_set, vec},
    option::of,
    prelude::*,
    sample::{select, subsequence},
};
use std::sync::LazyLock;
use tokio::runtime::{Builder, Runtime};

fn text(min: usize) -> impl Strategy<Value = String> {
    let chars = &[
        'a', 'B', '1', ' ', '\n', '"', '\\', '/', '{', 'é', '日', '😀', '\0',
    ];
    vec(select(chars), min..=8).prop_map(|chars| chars.into_iter().collect())
}

fn login() -> impl Strategy<Value = Login> {
    "[A-Za-z0-9-]{1,39}".prop_map(|name| Login::new(&name).unwrap())
}

fn account() -> impl Strategy<Value = Account> {
    login().prop_map(|login| Account::new(host(), login))
}

fn repository() -> impl Strategy<Value = RepositoryName> {
    (text(1), text(1)).prop_map(|(owner, name)| RepositoryName::new(owner, name).unwrap())
}

fn collapse_key() -> impl Strategy<Value = CollapseKey> {
    let category = select(&[
        AttentionCategory::Respond,
        AttentionCategory::Review,
        AttentionCategory::Approved,
        AttentionCategory::ReviewFollowUp,
        AttentionCategory::TeamRequest,
    ]);
    let section = prop_oneof![
        category.prop_map(SectionKey::Category),
        repository().prop_map(SectionKey::Repository),
    ];
    (section, of(text(1))).prop_map(|(section, group)| match group {
        None => CollapseKey::Section(section),
        Some(name) => CollapseKey::Group(section, GroupKey::new(name).unwrap()),
    })
}

fn shortcut() -> impl Strategy<Value = Shortcut> {
    let modifiers = &[
        Modifier::Control,
        Modifier::Alt,
        Modifier::Shift,
        Modifier::Meta,
    ];
    (subsequence(modifiers, 1..=4), "[A-Z0-9]")
        .prop_map(|(modifiers, key)| Shortcut::new(modifiers, key).unwrap())
}

fn settings() -> impl Strategy<Value = Settings> {
    let pattern = (text(0), any::<bool>())
        .prop_map(|(text, enabled)| PatternRule::new(PatternKind::FillInTemplate, text, enabled));
    let shipped = shipped();
    let language = select(vec![
        LanguagePreference::MatchSystem,
        LanguagePreference::Explicit(Locale::new("en", &shipped).unwrap()),
        LanguagePreference::Explicit(Locale::new("ja", &shipped).unwrap()),
    ]);
    (
        account(),
        vec(pattern, 0..=4),
        btree_set(repository(), 0..=3),
        btree_map(login(), any::<bool>(), 0..=3),
        language,
        (0u8..=100, 0u8..=100),
        (any::<bool>(), FadeDays::MIN.value()..=FadeDays::MAX.value()),
        select(&[View::ForYou, View::ByRepository]),
        btree_set(collapse_key(), 0..=4),
        any::<bool>(),
        of(shortcut()),
    )
        .prop_map(
            |(
                account,
                patterns,
                muted,
                bots,
                language,
                (background, text),
                (on, days),
                view,
                keys,
                launch_at_login,
                shortcut,
            )| {
                Settings::restore(SettingsParts {
                    account,
                    patterns,
                    muted_repositories: MutedRepositories::new(
                        muted.into_iter().map(|r| (host(), r)).collect(),
                    )
                    .unwrap(),
                    known_bots: KnownBots::new(bots.into_iter().collect()).unwrap(),
                    language,
                    dark_appearance: DarkAppearance::new(
                        AppearanceLevel::new(background).unwrap(),
                        AppearanceLevel::new(text).unwrap(),
                    ),
                    fading: Fading::new(on, FadeDays::new(days).unwrap()),
                    view,
                    collapse_state: CollapseState::new(keys.into_iter().collect()).unwrap(),
                    launch_at_login,
                    shortcut,
                })
            },
        )
}

fn timestamp() -> impl Strategy<Value = Timestamp> {
    prop_oneof![
        select(&[i64::MIN, -1, 0, 1, i64::MAX]),
        0i64..=4_102_444_800_000,
    ]
    .prop_map(Timestamp::new)
}

fn open_target() -> impl Strategy<Value = OpenTarget> {
    any::<u32>().prop_map(|id| target(&id.to_string()))
}

fn actor() -> impl Strategy<Value = Actor> {
    (
        login(),
        select(&[ActorKind::Human, ActorKind::Bot]),
        text(0),
    )
        .prop_map(|(login, kind, avatar)| Actor::new(login, kind, avatar))
}

fn opinion() -> impl Strategy<Value = ReviewOpinion> {
    let verdict = select(&[ReviewVerdict::Approved, ReviewVerdict::ChangesRequested]);
    (text(0), actor(), verdict, timestamp(), open_target()).prop_map(
        |(id, reviewer, verdict, time, target)| {
            ReviewOpinion::new(ReviewId::new(id), reviewer, verdict, time, target)
        },
    )
}

fn comment() -> impl Strategy<Value = Comment> {
    (text(0), actor(), timestamp(), text(0), open_target()).prop_map(
        |(id, author, time, excerpt, target)| {
            Comment::new(
                CommentId::new(id),
                author,
                time,
                Excerpt::new(&excerpt),
                target,
            )
        },
    )
}

fn failed_checks() -> impl Strategy<Value = FailedChecks> {
    let check =
        (text(1), open_target()).prop_map(|(name, target)| FailedCheck::new(name, target).unwrap());
    vec(check, 1..=2).prop_map(|checks| FailedChecks::new(checks).unwrap())
}

fn merge_inputs() -> impl Strategy<Value = MergeInputs> {
    let conflict = select(&[
        ConflictState::Mergeable,
        ConflictState::Conflicting,
        ConflictState::Unknown,
    ]);
    let state = select(&[
        MergeState::Clean,
        MergeState::HasHooks,
        MergeState::Unstable,
        MergeState::Blocked,
        MergeState::Behind,
        MergeState::Dirty,
        MergeState::Draft,
        MergeState::Unknown,
    ]);
    let decision = select(&[
        ReviewDecision::Approved,
        ReviewDecision::ChangesRequested,
        ReviewDecision::ReviewRequired,
    ]);
    let rollup = prop_oneof![
        Just(CheckRollup::None),
        Just(CheckRollup::Passing),
        Just(CheckRollup::Pending),
        failed_checks().prop_map(CheckRollup::Failing),
    ];
    (conflict, state, of(decision), rollup).prop_map(|(conflict, state, decision, rollup)| {
        MergeInputs::new(conflict, state, decision, rollup)
    })
}

fn readiness() -> impl Strategy<Value = MergeReadiness> {
    let blocker = prop_oneof![
        Just(Blocker::Conflict),
        failed_checks().prop_map(Blocker::FailedChecks),
        Just(Blocker::BehindBase),
    ];
    let reason = select(&[
        WaitReason::MoreApprovalsNeeded,
        WaitReason::ChecksRunning,
        WaitReason::Draft,
        WaitReason::Computing,
        WaitReason::Unknown,
    ]);
    prop_oneof![
        any::<bool>().prop_map(|non_required_check_failed| MergeReadiness::Ready {
            non_required_check_failed
        }),
        vec(blocker, 1..=3)
            .prop_map(|items| MergeReadiness::Blocked(Blockers::new(items).unwrap())),
        vec(reason, 1..=5)
            .prop_map(|items| MergeReadiness::Waiting(WaitReasons::new(items).unwrap())),
    ]
}

fn pull_request(number: u32) -> impl Strategy<Value = PullRequestSnapshot> {
    let request = (
        repository(),
        text(0),
        open_target(),
        actor(),
        any::<bool>(),
        timestamp(),
        merge_inputs(),
    )
        .prop_map(
            move |(repo, title, target, author, draft, updated, inputs)| {
                let reference = PullRequestRef::new(host(), repo, number).unwrap();
                PullRequestSnapshot::new(reference, title, target, author, draft, updated, inputs)
            },
        );
    let targets = subsequence(&[ReviewRequestTarget::Me, ReviewRequestTarget::Team], 0..=2);
    (
        request,
        targets,
        vec(opinion(), 0..=2),
        vec(
            (comment(), any::<bool>())
                .prop_map(|(last, participated)| ReviewThread::new(last, participated.into())),
            0..=2,
        ),
        vec(comment(), 0..=2),
        of((any::<u32>(), any::<u32>())),
        of(timestamp()),
        btree_set(text(0).prop_map(CommentId::new), 0..=2),
        btree_set(text(0).prop_map(ReviewId::new), 0..=2),
    )
        .prop_map(
            |(
                mut request,
                targets,
                opinions,
                threads,
                top_level,
                counts,
                push,
                comments,
                reviews,
            )| {
                if let Some((total, unresolved)) = counts {
                    request =
                        request.with_discussion_counts(DiscussionCounts::new(total, unresolved));
                }
                request
                    .with_reviews(targets, opinions)
                    .with_comments(threads, top_level)
                    .with_latest_viewer_push(push)
                    .with_seen_ids(comments, reviews)
            },
        )
}

fn tracked() -> impl Strategy<Value = TrackedPullRequests> {
    let requests = btree_set(1..=u32::MAX, 0..=4).prop_flat_map(|numbers| {
        numbers
            .into_iter()
            .map(|number| (pull_request(number), of(readiness()), of(timestamp())))
            .collect::<Vec<_>>()
    });
    (account(), of((timestamp(), requests)), of(timestamp())).prop_map(|(account, sync, closed)| {
        let mut tracked = TrackedPullRequests::new(account.clone());
        if let Some((fetched, entries)) = sync {
            let mut requests = Vec::new();
            let mut readiness = BTreeMap::new();
            let mut events = BTreeMap::new();
            for (request, ready, event) in entries {
                if let Some(ready) = ready {
                    readiness.insert(request.reference().clone(), ready);
                }
                if let Some(time) = event {
                    events.insert(request.reference().clone(), time);
                }
                requests.push(request);
            }
            let snapshot = Snapshot::new(fetched, Viewer::new(account), requests).unwrap();
            tracked.record_sync(snapshot, readiness, events).unwrap();
        }
        if let Some(time) = closed {
            tracked.record_panel_closed(time);
        }
        tracked
    })
}

fn runtime() -> Runtime {
    Builder::new_current_thread().build().unwrap()
}

proptest! {
    #![proptest_config(crate::proptest_config::config(64))]

    #[test]
    fn settings_round_trip(settings in settings()) {
        static RUNTIME: LazyLock<Runtime> = LazyLock::new(runtime);
        let dir = tempdir().unwrap();
        let store = FileSettingsStore::new(dir.path().into(), shipped());
        let loaded = RUNTIME.block_on(async {
            store.save(&settings).await.unwrap();
            store.load(settings.account()).await.unwrap()
        });
        prop_assert_eq!(loaded, Some(settings));
    }

    #[test]
    fn tracked_pull_requests_round_trip(tracked in tracked()) {
        static RUNTIME: LazyLock<Runtime> = LazyLock::new(runtime);
        let dir = tempdir().unwrap();
        let store = FileSnapshotStore::new(dir.path().into());
        let loaded = RUNTIME.block_on(async {
            store.save(&tracked).await.unwrap();
            store.load(tracked.account()).await.unwrap()
        });
        prop_assert_eq!(loaded, Some(tracked));
    }
}
