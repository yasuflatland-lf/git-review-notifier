use crate::fixtures::*;
use crate::strategies;
use pr_nudger_domain::{
    attention::MutedRepositories,
    identity::{KnownBots, PullRequestRef},
    merge_readiness::{MergeReadiness, WaitReason},
    pull_request::{CheckRollup, MergeState, ReviewRequestTarget, Snapshot},
    time::Timestamp,
    tracking::{TrackedPullRequests, TrackingError},
};
use proptest::{collection::vec, prelude::*};
use std::collections::BTreeMap;

fn snapshot(numbers: &[u32]) -> Snapshot {
    Snapshot::new(
        Timestamp::new(10),
        viewer("sora"),
        numbers
            .iter()
            .copied()
            .map(|number| pull_request("platform", number, "sora", "Title", 1))
            .collect(),
    )
    .unwrap()
}

#[test]
fn evaluate_fetched_rejects_a_snapshot_of_another_account() {
    let tracked = TrackedPullRequests::new(account("kai"));
    let result = tracked
        .evaluate_fetched(
            &snapshot(&[1]),
            &KnownBots::default(),
            &MutedRepositories::default(),
        )
        .unwrap_err();
    assert_eq!(result, TrackingError::ViewerMismatch);
}

#[test]
fn evaluate_fetched_uses_the_stored_readiness_as_the_previous_value() {
    let pr = with_checks("sora", false, MergeState::Unknown, CheckRollup::None);
    let reference = pr.reference().clone();
    let fetched = Snapshot::new(Timestamp::new(20), viewer("sora"), vec![pr]).unwrap();
    let mut tracked = TrackedPullRequests::new(account("sora"));
    let bots = KnownBots::default();
    let muted = MutedRepositories::default();
    let first = tracked.evaluate_fetched(&fetched, &bots, &muted).unwrap();
    assert_eq!(first[0].readiness, waiting(vec![WaitReason::Computing]));

    let previous = Snapshot::new(
        Timestamp::new(10),
        viewer("sora"),
        vec![with_checks(
            "sora",
            false,
            MergeState::Clean,
            CheckRollup::None,
        )],
    )
    .unwrap();
    tracked
        .record_sync(
            previous,
            BTreeMap::from([(reference, READY)]),
            BTreeMap::new(),
        )
        .unwrap();
    let current = tracked.evaluate_fetched(&fetched, &bots, &muted).unwrap();
    assert_eq!(current[0].readiness, READY);
}

#[test]
fn evaluate_stored_skips_pull_requests_without_a_stored_readiness() {
    let mut tracked = TrackedPullRequests::new(account("sora"));
    let bots = KnownBots::default();
    let muted = MutedRepositories::default();
    assert!(tracked.evaluate_stored(&bots, &muted).is_empty());
    let stored = reference("platform", 2);
    tracked
        .record_sync(
            snapshot(&[1, 2]),
            BTreeMap::from([(stored.clone(), READY)]),
            BTreeMap::new(),
        )
        .unwrap();
    let items = tracked.evaluate_stored(&bots, &muted);
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].pull_request.reference(), &stored);
    assert_eq!(items[0].readiness, READY);
    assert!(items[0].attention.is_none());
}

#[test]
fn display_items_hold_only_classified_pull_requests() {
    let mut tracked = TrackedPullRequests::new(account("sora"));
    let review = |number| {
        pull_request("platform", number, "kai", "Fix", 1)
            .with_reviews(vec![ReviewRequestTarget::Me], vec![])
    };
    let snapshot = Snapshot::new(
        Timestamp::new(10),
        viewer("sora"),
        vec![
            review(1),
            review(2),
            pull_request("platform", 3, "sora", "Title", 1),
            review(4),
        ],
    )
    .unwrap();
    let first = reference("platform", 1);
    let second = reference("platform", 2);
    tracked
        .record_sync(
            snapshot,
            BTreeMap::from([
                (first.clone(), READY),
                (second.clone(), READY),
                (reference("platform", 3), READY),
            ]),
            BTreeMap::from([(first.clone(), Timestamp::new(10))]),
        )
        .unwrap();

    let items = tracked.display_items(&KnownBots::default(), &MutedRepositories::default());
    assert_eq!(items.keys().copied().collect::<Vec<_>>(), [&first, &second]);
    for (reference, item) in items {
        assert_eq!(item.has_new_activity, tracked.has_new_activity(reference));
    }
}

#[test]
fn unmuted_new_activity_ignores_muted_repositories() {
    let muted = MutedRepositories::new(vec![(host(), repository("platform"))]).unwrap();
    let mut tracked = TrackedPullRequests::new(account("sora"));
    tracked
        .record_sync(
            snapshot(&[1]),
            BTreeMap::new(),
            BTreeMap::from([(reference("platform", 1), Timestamp::new(10))]),
        )
        .unwrap();
    assert!(!tracked.has_unmuted_new_activity(&muted));

    let reference = reference("other", 1);
    let pr = pull_request("other", 1, "sora", "Title", 1);
    let time = Timestamp::new(20);
    let current = Snapshot::new(
        time,
        viewer("sora"),
        vec![pull_request("platform", 1, "sora", "Title", 1), pr],
    )
    .unwrap();
    tracked
        .record_sync(
            current,
            BTreeMap::new(),
            BTreeMap::from([(reference, time)]),
        )
        .unwrap();
    assert!(tracked.has_unmuted_new_activity(&muted));

    tracked.record_panel_closed(time);
    assert!(!tracked.has_unmuted_new_activity(&muted));
}

#[test]
fn sync_rejects_another_viewer_without_changing_tracked_pull_requests() {
    let mut tracked = TrackedPullRequests::new(account("sora"));
    tracked
        .record_sync(snapshot(&[1]), BTreeMap::new(), BTreeMap::new())
        .unwrap();
    let before = tracked.clone();
    let foreign = Snapshot::new(
        Timestamp::new(20),
        viewer("kai"),
        vec![pull_request("platform", 1, "sora", "Title", 1)],
    )
    .unwrap();

    let result = tracked.record_sync(
        foreign,
        BTreeMap::from([(reference("platform", 1), READY)]),
        BTreeMap::from([(reference("platform", 1), Timestamp::new(15))]),
    );
    assert_eq!(result, Err(TrackingError::ViewerMismatch));
    assert_eq!(tracked, before);
}

#[test]
fn sync_preserves_history_only_for_current_requests() {
    let mut tracked = TrackedPullRequests::new(account("sora"));
    let a = reference("platform", 1);
    let b = reference("platform", 2);
    let waiting = waiting(vec![WaitReason::Computing]);
    let time = Timestamp::new(4);
    tracked
        .record_sync(
            snapshot(&[1, 2]),
            BTreeMap::from([(a.clone(), READY), (b.clone(), READY)]),
            BTreeMap::from([(a.clone(), time), (b.clone(), time)]),
        )
        .unwrap();
    assert!(tracked.has_new_activity(&a));
    tracked.record_panel_closed(time);
    assert!(!tracked.has_new_activity(&a));
    tracked
        .record_sync(
            snapshot(&[1, 3]),
            BTreeMap::from([(reference("platform", 4), READY)]),
            BTreeMap::from([
                (a.clone(), Timestamp::new(3)),
                (reference("platform", 4), time),
            ]),
        )
        .unwrap();
    assert_eq!(tracked.snapshot(), Some(&snapshot(&[1, 3])));
    assert_eq!(tracked.readiness(), &BTreeMap::from([(a.clone(), READY)]));
    assert_eq!(tracked.event_times(), &BTreeMap::from([(a.clone(), time)]));
    assert!(!tracked.has_new_activity(&reference("platform", 3)));
    tracked
        .record_sync(
            snapshot(&[1]),
            BTreeMap::from([(a.clone(), waiting.clone())]),
            BTreeMap::from([(a.clone(), Timestamp::new(5))]),
        )
        .unwrap();
    assert!(tracked.has_new_activity(&a));
    assert_eq!(tracked.readiness()[&a], waiting);
    let mut restored = TrackedPullRequests::new(tracked.account().clone());
    restored
        .record_sync(
            tracked.snapshot().unwrap().clone(),
            tracked.readiness().clone(),
            tracked.event_times().clone(),
        )
        .unwrap();
    restored.record_panel_closed(tracked.panel_closed_at().unwrap());
    assert_eq!(tracked, restored);
    tracked
        .record_sync(snapshot(&[1]), BTreeMap::new(), BTreeMap::new())
        .unwrap();
    assert_eq!(tracked, restored);
}

#[derive(Debug)]
struct SyncInput {
    snapshot: Snapshot,
    readiness: BTreeMap<PullRequestRef, MergeReadiness>,
    event_times: BTreeMap<PullRequestRef, Timestamp>,
}

impl SyncInput {
    fn record(self, tracked: &mut TrackedPullRequests) -> Result<(), TrackingError> {
        tracked.record_sync(self.snapshot, self.readiness, self.event_times)
    }
}

fn sync_input(snapshot: Snapshot) -> impl Strategy<Value = SyncInput> {
    let size = snapshot.pull_requests().len();
    (
        proptest::collection::btree_map(
            strategies::pull_request_ref(),
            strategies::readiness(),
            0..=4,
        ),
        proptest::collection::btree_map(
            strategies::pull_request_ref(),
            strategies::timestamp(),
            0..=4,
        ),
        vec(proptest::option::of(strategies::readiness()), size),
        vec(proptest::option::of(strategies::timestamp()), size),
    )
        .prop_map(move |(mut readiness, mut event_times, states, times)| {
            let keys = snapshot.pull_requests().keys();
            for (key, state) in keys.clone().zip(states) {
                if let Some(state) = state {
                    readiness.insert(key.clone(), state);
                }
            }
            for (key, time) in keys.zip(times) {
                if let Some(time) = time {
                    event_times.insert(key.clone(), time);
                }
            }
            SyncInput {
                snapshot: snapshot.clone(),
                readiness,
                event_times,
            }
        })
}

fn two_syncs() -> impl Strategy<Value = (SyncInput, SyncInput)> {
    strategies::snapshot().prop_flat_map(|first| {
        // Reuse references often enough to compare independently generated history.
        let second = prop_oneof![Just(first.clone()), strategies::snapshot()];
        (sync_input(first), second.prop_flat_map(sync_input))
    })
}

proptest! {
    #![proptest_config(strategies::config())]

    #[test]
    fn recorded_history_covers_only_current_pull_requests((first, second) in two_syncs()) {
        let mut tracked = TrackedPullRequests::new(strategies::viewer().account().clone());
        for input in [first, second] {
            let snapshot = input.snapshot.clone();
            input.record(&mut tracked).unwrap();
            for key in tracked.readiness().keys().chain(tracked.event_times().keys()) {
                prop_assert!(snapshot.pull_requests().contains_key(key));
            }
        }
    }

    #[test]
    fn event_times_never_go_back((first, second) in two_syncs()) {
        let mut tracked = TrackedPullRequests::new(strategies::viewer().account().clone());
        first.record(&mut tracked).unwrap();
        let before = tracked.event_times().clone();
        second.record(&mut tracked).unwrap();
        for (key, time) in tracked.event_times() {
            if let Some(previous) = before.get(key) {
                prop_assert!(time >= previous);
            }
        }
    }

    #[test]
    fn a_foreign_snapshot_changes_nothing((first, mut second) in two_syncs(), closed in strategies::timestamp()) {
        let mut tracked = TrackedPullRequests::new(strategies::viewer().account().clone());
        first.record(&mut tracked).unwrap();
        tracked.record_panel_closed(closed);
        let before = tracked.clone();
        second.snapshot = Snapshot::new(
            second.snapshot.fetched_at(), viewer("sora"),
            second.snapshot.pull_requests().values().cloned().collect(),
        ).unwrap();
        prop_assert_eq!(second.record(&mut tracked), Err(TrackingError::ViewerMismatch));
        prop_assert_eq!(tracked, before);
    }
}
