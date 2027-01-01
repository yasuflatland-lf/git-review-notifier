use crate::{fixtures::pull_request, strategies};
use pr_nudger_domain::{
    identity::PullRequestRef,
    pull_request::PullRequestSnapshot,
    refresh::{DetailRequest, Refresh, RefreshError, assemble},
    time::Timestamp,
};
use proptest::{collection::btree_set, option, prelude::*, sample::select};
use std::collections::BTreeMap;

#[derive(Debug)]
struct Listed {
    reference: PullRequestRef,
    detail: DetailRequest,
    entry: Option<PullRequestSnapshot>,
}

fn listed() -> impl Strategy<Value = Vec<Listed>> {
    btree_set(strategies::pull_request_ref(), 0..=6).prop_flat_map(|refs| {
        refs.into_iter()
            .map(|reference| {
                let detail = select(vec![
                    DetailRequest::NotNeeded,
                    DetailRequest::Succeeded,
                    DetailRequest::Failed,
                ]);
                let entry = option::of(strategies::pull_request(reference.clone()));
                (Just(reference), detail, entry).prop_map(|(reference, detail, entry)| Listed {
                    reference,
                    detail,
                    entry,
                })
            })
            .collect::<Vec<_>>()
    })
}

proptest! {
    #![proptest_config(strategies::config())]

    #[test]
    fn assemble_keeps_previous_entries_and_fails_only_when_details_all_fail(
        previous in option::of(strategies::snapshot()),
        listed in listed(),
        fetched_at in strategies::timestamp(),
    ) {
        let viewer = strategies::viewer();
        let mut refreshes = Vec::new();
        let mut expected = BTreeMap::new();
        let mut requests = Vec::new();
        for item in listed {
            if item.detail != DetailRequest::NotNeeded {
                requests.push(item.detail);
            }
            if let Some(entry) = item.entry {
                refreshes.push(Refresh::current(entry.clone(), item.detail));
                expected.insert(item.reference, entry);
            } else {
                if let Some(old) = previous.as_ref().and_then(|s| s.pull_requests().get(&item.reference)) {
                    expected.insert(item.reference.clone(), old.clone());
                }
                refreshes.push(Refresh::unreadable(item.reference, item.detail));
            }
        }
        let should_fail = requests.len() > usize::from(previous.is_some())
            && requests.iter().all(|&detail| detail == DetailRequest::Failed);
        let result = assemble(fetched_at, viewer.clone(), previous.as_ref(), refreshes);
        prop_assert_eq!(result == Err(RefreshError::AllDetailsFailed), should_fail);
        if !should_fail {
            let snapshot = result.unwrap();
            prop_assert_eq!(snapshot.fetched_at(), fetched_at);
            prop_assert_eq!(snapshot.viewer(), &viewer);
            prop_assert_eq!(snapshot.pull_requests(), &expected);
        }
    }
}

#[test]
fn two_refreshes_for_one_pull_request_are_rejected() {
    let entry = pull_request("api", 1, "ken", "Fix login", 10);
    let refresh = Refresh::current(entry, DetailRequest::NotNeeded);
    assert_eq!(
        assemble(
            Timestamp::new(11),
            strategies::viewer(),
            None,
            vec![refresh.clone(), refresh]
        ),
        Err(RefreshError::DuplicatePullRequest)
    );
}
