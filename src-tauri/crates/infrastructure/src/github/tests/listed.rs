use super::super::{convert, detail::check_run_conclusion, listed as mappings};
use super::*;
use pr_nudger_domain::pull_request::{CheckRunConclusion, StatusState};
use proptest::string::string_regex;

struct Mapping {
    known: &'static [&'static str],
    reason: &'static str,
    check: fn(),
    error: fn(&str) -> Option<String>,
}

// Keep the expected values typed even though each mapper returns a different enum.
macro_rules! mapping {
    ($map:expr, $reason:literal, $($name:literal => $value:expr),+ $(,)?) => {
        Mapping {
            known: &[$($name),+],
            reason: $reason,
            check: || {
                for (name, expected) in [$(($name, $value)),+] {
                    assert_eq!(($map)(name).unwrap(), expected, "{name}");
                }
            },
            error: |name| ($map)(name).err().map(|e| e.to_string()),
        }
    };
}

const MAPPINGS: &[Mapping] = &[
    mapping!(mappings::conflict_state, "unknown mergeable value",
        "MERGEABLE" => ConflictState::Mergeable,
        "CONFLICTING" => ConflictState::Conflicting,
        "UNKNOWN" => ConflictState::Unknown,
    ),
    mapping!(mappings::merge_state, "unknown merge state",
        "CLEAN" => MergeState::Clean,
        "HAS_HOOKS" => MergeState::HasHooks,
        "UNSTABLE" => MergeState::Unstable,
        "BLOCKED" => MergeState::Blocked,
        "BEHIND" => MergeState::Behind,
        "DIRTY" => MergeState::Dirty,
        "DRAFT" => MergeState::Draft,
        "UNKNOWN" => MergeState::Unknown,
    ),
    mapping!(mappings::review_decision, "unknown review decision",
        "APPROVED" => ReviewDecision::Approved,
        "CHANGES_REQUESTED" => ReviewDecision::ChangesRequested,
        "REVIEW_REQUIRED" => ReviewDecision::ReviewRequired,
    ),
    mapping!(mappings::review_verdict, "unknown review state",
        "APPROVED" => Some(ReviewVerdict::Approved),
        "CHANGES_REQUESTED" => Some(ReviewVerdict::ChangesRequested),
        "DISMISSED" => None,
        "COMMENTED" => None,
        "PENDING" => None,
    ),
    mapping!(convert::status, "unknown status state",
        "ERROR" => StatusState::Error,
        "EXPECTED" => StatusState::Expected,
        "FAILURE" => StatusState::Failure,
        "PENDING" => StatusState::Pending,
        "SUCCESS" => StatusState::Success,
    ),
    mapping!(|name| check_run_conclusion(Some(name)), "unknown check conclusion",
        "ACTION_REQUIRED" => Some(CheckRunConclusion::ActionRequired),
        "CANCELLED" => Some(CheckRunConclusion::Cancelled),
        "FAILURE" => Some(CheckRunConclusion::Failure),
        "NEUTRAL" => Some(CheckRunConclusion::Neutral),
        "SKIPPED" => Some(CheckRunConclusion::Skipped),
        "STALE" => Some(CheckRunConclusion::Stale),
        "STARTUP_FAILURE" => Some(CheckRunConclusion::StartupFailure),
        "SUCCESS" => Some(CheckRunConclusion::Success),
        "TIMED_OUT" => Some(CheckRunConclusion::TimedOut),
    ),
];

#[test]
fn github_values_map_to_domain_values() {
    for mapping in MAPPINGS {
        (mapping.check)();
    }
    assert_eq!(check_run_conclusion(None).unwrap(), None);

    let mut node = summary()["data"]["nodes"][0].take();
    node["reviewDecision"] = Value::Null;
    let pr = converted(node, fixture("comments"));
    assert_eq!(pr.merge_inputs().review_decision(), None);
}

proptest! {
    #![proptest_config(crate::proptest_config::config(256))]

    #[test]
    fn unknown_enum_values_are_rejected_with_their_reason(
        index in 0..MAPPINGS.len(),
        value in string_regex("[A-Z_]{0,20}").unwrap(),
    ) {
        let mapping = &MAPPINGS[index];
        prop_assume!(!mapping.known.contains(&value.as_str()));
        prop_assert_eq!((mapping.error)(&value), Some(mapping.reason.to_owned()));
    }
}

#[test]
fn latest_viewer_push_counts_the_web_commit_but_skips_later_commits_by_kim_and_a_merge() {
    let pr = converted(summary()["data"]["nodes"][0].take(), fixture("comments"));
    assert_eq!(
        pr.latest_viewer_push(),
        Some(convert::timestamp("2026-12-29T10:00:00Z").unwrap())
    );
}

#[test]
fn unknown_reviewer_type_is_ignored() {
    let mut node = fixture("summaries")["data"]["nodes"][0].take();
    let baseline = converted(node.clone(), fixture("comments"));
    node["reviewRequests"]["nodes"]
        .as_array_mut()
        .unwrap()
        .push(json!({"requestedReviewer": {"__typename": "NewKind"}}));
    let pr = converted(node, fixture("comments"));
    assert_eq!(pr.review_requests(), baseline.review_requests());
}
