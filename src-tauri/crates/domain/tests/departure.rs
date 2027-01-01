use crate::{fixtures::pull_request, strategies};
use pr_nudger_domain::{
    departure::{SearchCutoffs, lookup_candidates},
    pull_request::ReviewRequestTarget,
    time::Timestamp,
};
use proptest::{option, prelude::*};

#[test]
fn possible_searches_follow_the_previous_entry() {
    let viewer = strategies::viewer();
    let later = Some(Timestamp::new(11));
    for (author, requested, reviewed, possible) in [
        ("mika", true, true, [true, false, false]),
        ("ken", true, false, [false, true, false]),
        ("ken", false, true, [false, false, true]),
        ("ken", true, true, [false, true, true]),
        ("ken", false, false, [false, true, true]),
    ] {
        let targets = if requested {
            vec![ReviewRequestTarget::Me]
        } else {
            vec![]
        };
        let entry = pull_request("api", 1, author, "Fix login", 10)
            .with_reviews(targets, vec![])
            .with_viewer_latest_review(reviewed.then_some(Timestamp::new(9)));
        for mask in 0..8 {
            let times = [1, 2, 4].map(|bit| if mask & bit != 0 { later } else { None });
            let [a, b, c] = times;
            let expected = possible
                .iter()
                .zip(times)
                .all(|(&needed, time)| !needed || time.is_some());
            assert_eq!(
                SearchCutoffs::new(a, b, c).fell_off(&entry, &viewer),
                expected,
                "{author}, requested={requested}, reviewed={reviewed}, cutoffs={times:?}"
            );
        }
    }
}

fn cutoff_times() -> impl Strategy<Value = [Option<Timestamp>; 3]> {
    prop::array::uniform3(option::of(strategies::timestamp()))
}

proptest! {
    #![proptest_config(strategies::config())]

    #[test]
    fn a_tie_or_a_missing_cutoff_keeps_an_entry_eligible(
        entry in strategies::pull_request_ref().prop_flat_map(strategies::pull_request),
        review in option::of(strategies::timestamp()),
        times in cutoff_times(),
    ) {
        let viewer = strategies::viewer();
        let entry = entry.with_viewer_latest_review(review);
        let authored = entry.author().login() == viewer.account().login();
        let requested = !entry.review_requests().is_empty();
        let reviewed = review.is_some();
        let possible = [
            authored,
            !authored && (requested || !reviewed),
            !authored && (reviewed || !requested),
        ];
        let fell_off = |[a, b, c]: [Option<Timestamp>; 3]| {
            SearchCutoffs::new(a, b, c).fell_off(&entry, &viewer)
        };
        for (i, needed) in possible.into_iter().enumerate() {
            if needed && times[i].is_none_or(|time| time <= entry.updated_at()) {
                prop_assert!(!fell_off(times));
            }
            // Force ties even when the generated timestamps are far apart.
            for replacement in [None, Some(entry.updated_at()), Some(Timestamp::new(i64::MAX))] {
                let mut changed = times;
                changed[i] = replacement;
                if !needed {
                    prop_assert_eq!(fell_off(changed), fell_off(times));
                } else if replacement == Some(entry.updated_at()) {
                    prop_assert!(!fell_off(changed));
                }
            }
        }
    }

    #[test]
    fn lookup_candidates_are_the_missing_entries_that_did_not_fall_off(
        previous in strategies::snapshot(),
        current in strategies::snapshot(),
        times in cutoff_times(),
    ) {
        let [authored, requested, reviewed] = times;
        let cutoffs = SearchCutoffs::new(authored, requested, reviewed);
        let viewer = previous.viewer();
        let expected: Vec<_> = previous.pull_requests().values()
            .filter(|entry| !current.pull_requests().contains_key(entry.reference()))
            .filter(|entry| !cutoffs.fell_off(entry, viewer))
            .map(|entry| entry.reference())
            .collect();
        prop_assert_eq!(lookup_candidates(&previous, &current, &cutoffs, viewer), expected);
    }
}
