use crate::fixtures::*;
use crate::strategies;
use grn_domain::{error::ValueError, merge_readiness::*, pull_request::*, time::Timestamp};
use proptest::{prelude::*, sample::select};

fn check_results() -> [(CheckResult, bool); 15] {
    use CheckResult::{Run, Status};
    use CheckRunConclusion::*;
    [
        (Run(None), false),
        (Run(Some(ActionRequired)), true),
        (Run(Some(Cancelled)), true),
        (Run(Some(Failure)), true),
        (Run(Some(Neutral)), false),
        (Run(Some(Skipped)), false),
        (Run(Some(Stale)), true),
        (Run(Some(StartupFailure)), true),
        (Run(Some(Success)), false),
        (Run(Some(TimedOut)), true),
        (Status(StatusState::Error), true),
        (Status(StatusState::Expected), false),
        (Status(StatusState::Failure), true),
        (Status(StatusState::Pending), false),
        (Status(StatusState::Success), false),
    ]
}

#[test]
fn only_the_listed_results_are_failures() {
    for (result, failure) in check_results() {
        assert_eq!(result.is_failure(), failure, "{result:?}");
    }
}

fn fetched_check() -> impl Strategy<Value = (FetchedCheck, Option<FailedCheck>)> {
    (
        "[a-c]{1,2}",
        select(check_results().to_vec()),
        proptest::option::of((1..=6).prop_map(|id| target(&format!("web/actions/runs/{id}")))),
    )
        .prop_map(|(name, (result, failure), url)| {
            let expected = failure.then(|| {
                FailedCheck::new(
                    name.clone(),
                    url.clone().unwrap_or_else(|| target("web/pull/2/checks")),
                )
                .unwrap()
            });
            (FetchedCheck::new(name, result, url), expected)
        })
}

proptest! {
    #![proptest_config(strategies::config())]

    #[test]
    fn failed_checks_keep_the_failures_in_order(
        cases in proptest::collection::vec(fetched_check(), 0..=6),
    ) {
        let (checks, expected): (Vec<_>, Vec<_>) = cases.into_iter().unzip();
        let expected: Vec<_> = expected.into_iter().flatten().collect();
        let actual = FailedChecks::from_fetched(checks, &target("web/pull/2"));
        if expected.is_empty() {
            prop_assert_eq!(actual, Err(ValueError::EmptyFailedChecks));
        } else {
            let failed = actual.unwrap();
            prop_assert_eq!(failed.items(), expected.as_slice());
        }
    }
}

#[test]
fn an_empty_name_is_rejected_only_on_a_failed_check() {
    let pr = target("web/pull/2");
    let failure = CheckResult::Status(StatusState::Failure);
    let empty = FetchedCheck::new(String::new(), failure, None);
    assert_eq!(
        FailedChecks::from_fetched(vec![empty], &pr),
        Err(ValueError::EmptyCheckName)
    );

    let passing = FetchedCheck::new(
        String::new(),
        CheckResult::Status(StatusState::Success),
        None,
    );
    let failed = FetchedCheck::new("lint".into(), failure, None);
    let checks = FailedChecks::from_fetched(vec![passing, failed], &pr).unwrap();
    assert_eq!(
        checks.items(),
        &[FailedCheck::new("lint".into(), pr.checks_tab().unwrap()).unwrap()]
    );
}

fn failed_checks() -> FailedChecks {
    let checks = ["build", "lint", "test", "docs", "package"]
        .into_iter()
        .enumerate()
        .map(|(index, name)| {
            FailedCheck::new(
                name.into(),
                target(&format!("platform/actions/runs/{index}")),
            )
            .unwrap()
        })
        .collect();
    FailedChecks::new(checks).unwrap()
}

#[test]
fn status_lines_name_three_failed_checks_at_most() {
    let all = failed_checks();
    for (count, expected_names, expected_more) in [
        (1, &["build"][..], 0),
        (3, &["build", "lint", "test"], 0),
        (4, &["build", "lint", "test"], 1),
        (5, &["build", "lint", "test"], 2),
    ] {
        let checks = FailedChecks::new(all.items()[..count].to_vec()).unwrap();
        let (named, more) = checks.listed();
        let names: Vec<_> = named.iter().map(FailedCheck::name).collect();
        assert_eq!(names, expected_names, "{count} failed checks");
        assert_eq!(more, expected_more, "{count} failed checks");
    }
}

#[test]
fn evaluates_merge_readiness_in_specification_order() {
    use Blocker::{BehindBase, Conflict};
    use CheckRollup::{Failing, Passing, Pending};
    use ConflictState::{Conflicting, Mergeable};
    use MergeState::{Behind, Blocked, Clean, Dirty, HasHooks, Unstable};
    use WaitReason::*;

    let approved = Some(ReviewDecision::Approved);
    let required = Some(ReviewDecision::ReviewRequired);
    let unstable = MergeReadiness::Ready {
        non_required_check_failed: true,
    };
    let previous = blocked(vec![BehindBase]);
    let cases = [
        (
            "unknown conflict preserves the previous blocker",
            MergeInputs::new(ConflictState::Unknown, Dirty, approved, Passing),
            false,
            Some(&previous),
            previous.clone(),
        ),
        (
            "unknown merge state without history waits for computation",
            MergeInputs::new(Conflicting, MergeState::Unknown, approved, Passing),
            false,
            None,
            waiting(vec![Computing]),
        ),
        (
            "conflicting",
            MergeInputs::new(Conflicting, Clean, approved, Passing),
            false,
            None,
            blocked(vec![Conflict]),
        ),
        (
            "blocked with failed checks retains all five checks in order",
            MergeInputs::new(Mergeable, Blocked, approved, Failing(failed_checks())),
            false,
            None,
            blocked(vec![Blocker::FailedChecks(failed_checks())]),
        ),
        (
            "behind base",
            MergeInputs::new(Mergeable, Behind, approved, Passing),
            false,
            None,
            blocked(vec![BehindBase]),
        ),
        (
            "conflict precedes failed checks and blockers override waits",
            MergeInputs::new(Conflicting, Blocked, required, Failing(failed_checks())),
            true,
            None,
            blocked(vec![Conflict, Blocker::FailedChecks(failed_checks())]),
        ),
        (
            "more approvals needed",
            MergeInputs::new(Mergeable, Clean, required, Passing),
            false,
            None,
            waiting(vec![MoreApprovalsNeeded]),
        ),
        (
            "checks running",
            MergeInputs::new(Mergeable, Clean, approved, Pending),
            false,
            None,
            waiting(vec![ChecksRunning]),
        ),
        (
            "draft",
            MergeInputs::new(Mergeable, Clean, approved, Passing),
            true,
            None,
            waiting(vec![Draft]),
        ),
        (
            "draft merge state without the draft flag",
            MergeInputs::new(Mergeable, MergeState::Draft, None, CheckRollup::None),
            false,
            None,
            waiting(vec![Draft]),
        ),
        (
            "blocked without an explanation",
            MergeInputs::new(Mergeable, Blocked, None, CheckRollup::None),
            false,
            None,
            waiting(vec![Unknown]),
        ),
        (
            "known waits appear in order and exclude unknown",
            MergeInputs::new(Mergeable, Blocked, required, Pending),
            true,
            None,
            waiting(vec![MoreApprovalsNeeded, ChecksRunning, Draft]),
        ),
        (
            "clean replaces previous blocker",
            MergeInputs::new(Mergeable, Clean, approved, Passing),
            false,
            Some(&previous),
            READY,
        ),
        (
            "unstable alone sets the non-required check flag",
            MergeInputs::new(Mergeable, Unstable, approved, CheckRollup::None),
            false,
            None,
            unstable,
        ),
        (
            "unstable with running checks waits",
            MergeInputs::new(Mergeable, Unstable, approved, Pending),
            false,
            None,
            waiting(vec![ChecksRunning]),
        ),
        (
            "hooks with a failing rollup are ready without the note",
            MergeInputs::new(Mergeable, HasHooks, approved, Failing(failed_checks())),
            false,
            None,
            READY,
        ),
        (
            "a failing rollup outside the blocked state does not block",
            MergeInputs::new(Mergeable, Clean, approved, Failing(failed_checks())),
            false,
            None,
            READY,
        ),
        (
            "changes requested alone does not wait",
            MergeInputs::new(
                Mergeable,
                Clean,
                Some(ReviewDecision::ChangesRequested),
                Passing,
            ),
            false,
            None,
            READY,
        ),
        (
            "a dirty merge state is a conflict",
            MergeInputs::new(Mergeable, Dirty, approved, Passing),
            false,
            None,
            blocked(vec![Conflict]),
        ),
        (
            "conflict precedes behind base",
            MergeInputs::new(Conflicting, Behind, approved, Passing),
            false,
            None,
            blocked(vec![Conflict, BehindBase]),
        ),
    ];

    for (name, inputs, is_draft, previous, expected) in cases {
        assert_eq!(
            evaluate(&with_merge_inputs(inputs.clone(), is_draft), previous),
            expected,
            "{name}: c={:?}, s={:?}, d={:?}, r={:?}, is_draft={is_draft}, previous={previous:?}",
            inputs.conflict_state(),
            inputs.merge_state(),
            inputs.review_decision(),
            inputs.check_rollup()
        );
    }
}

#[test]
fn every_input_keeps_the_evaluation_shape() {
    use ConflictState::{Conflicting, Mergeable};
    use MergeState::{Behind, Blocked, Clean, Dirty, Draft, HasHooks, Unstable};
    use ReviewDecision::{Approved, ChangesRequested, ReviewRequired};

    // Keep each list exhaustive when GitHub adds a state.
    for c in [Mergeable, Conflicting, ConflictState::Unknown] {
        match c {
            Mergeable | Conflicting | ConflictState::Unknown => {}
        }
        for s in [
            Clean,
            HasHooks,
            Unstable,
            Blocked,
            Behind,
            Dirty,
            Draft,
            MergeState::Unknown,
        ] {
            match s {
                Clean
                | HasHooks
                | Unstable
                | Blocked
                | Behind
                | Dirty
                | Draft
                | MergeState::Unknown => {}
            }
            for d in [
                None,
                Some(Approved),
                Some(ChangesRequested),
                Some(ReviewRequired),
            ] {
                match d {
                    None | Some(Approved | ChangesRequested | ReviewRequired) => {}
                }
                for r in [
                    CheckRollup::None,
                    CheckRollup::Passing,
                    CheckRollup::Pending,
                    CheckRollup::Failing(failed_checks()),
                ] {
                    match r {
                        CheckRollup::None
                        | CheckRollup::Passing
                        | CheckRollup::Pending
                        | CheckRollup::Failing(_) => {}
                    }
                    let inputs = MergeInputs::new(c, s, d, r);
                    for is_draft in [false, true] {
                        assert_evaluation_shape(&inputs, is_draft);
                    }
                }
            }
        }
    }
}

fn assert_evaluation_shape(inputs: &MergeInputs, is_draft: bool) {
    use MergeState::{Clean, HasHooks, Unstable};
    use WaitReason::*;

    let c = inputs.conflict_state();
    let s = inputs.merge_state();
    let d = inputs.review_decision();
    let r = inputs.check_rollup();
    let history = blocked(vec![Blocker::BehindBase]);
    let pr = with_merge_inputs(inputs.clone(), is_draft);
    let without_history = evaluate(&pr, None);
    let with_history = evaluate(&pr, Some(&history));

    for (previous, result) in [(None, &without_history), (Some(&history), &with_history)] {
        let case = format!(
            "c={c:?}, s={s:?}, d={d:?}, r={r:?}, is_draft={is_draft}, previous={previous:?}"
        );
        if c == ConflictState::Unknown || s == MergeState::Unknown {
            match previous {
                Some(value) => assert_eq!(result, value, "{case}"),
                None => assert_eq!(result, &waiting(vec![Computing]), "{case}"),
            }
            continue;
        }
        if previous.is_some() {
            assert_eq!(result, &without_history, "{case}");
        }

        match result {
            MergeReadiness::Blocked(blockers) => {
                let items = blockers.items();
                assert!(
                    items.is_sorted_by(|a, b| a.kind() < b.kind()),
                    "{case}: {items:?}"
                );
                for item in items {
                    if let Blocker::FailedChecks(checks) = item {
                        assert_eq!(r, &CheckRollup::Failing(checks.clone()), "{case}");
                    }
                }
            }
            MergeReadiness::Waiting(reasons) => {
                let items = reasons.items();
                let rank = |reason: &WaitReason| match reason {
                    MoreApprovalsNeeded => 0,
                    ChecksRunning => 1,
                    Draft => 2,
                    Unknown => 3,
                    Computing => unreachable!(),
                };
                assert!(!items.contains(&Computing), "{case}");
                if items.contains(&Unknown) {
                    assert_eq!(items, &[Unknown], "{case}");
                }
                assert!(
                    items.is_sorted_by(|a, b| rank(a) < rank(b)),
                    "{case}: {items:?}"
                );
            }
            MergeReadiness::Ready {
                non_required_check_failed,
            } => {
                assert!(matches!(s, Clean | HasHooks | Unstable), "{case}");
                assert!(!is_draft, "{case}");
                assert_eq!(c, ConflictState::Mergeable, "{case}");
                assert_eq!(*non_required_check_failed, s == Unstable, "{case}");
            }
        }
    }
}

proptest! {
    #![proptest_config(strategies::config())]

    #[test]
    fn a_previous_value_matters_only_while_github_is_computing(
        inputs in strategies::merge_inputs(), is_draft in any::<bool>(),
        previous in prop::option::of(strategies::readiness()),
    ) {
        let computing = inputs.conflict_state() == ConflictState::Unknown
            || inputs.merge_state() == MergeState::Unknown;
        let pr = with_merge_inputs(inputs, is_draft);
        let result = evaluate(&pr, previous.as_ref());
        if computing {
            prop_assert_eq!(&result, &previous.unwrap_or_else(|| waiting(vec![WaitReason::Computing])));
        } else {
            prop_assert_eq!(&result, &evaluate(&pr, None));
        }
        prop_assert_eq!(evaluate(&pr, Some(&result)), result);
    }
}

fn conflicting_request() -> PullRequestSnapshot {
    PullRequestSnapshot::new(
        reference("platform", 9),
        "Update dependencies".into(),
        target("platform/pull/9"),
        actor("sora"),
        false,
        Timestamp::new(1),
        MergeInputs::new(
            ConflictState::Conflicting,
            MergeState::Blocked,
            None,
            CheckRollup::Failing(
                FailedChecks::new(vec![
                    FailedCheck::new("other".into(), target("platform/actions/runs/100")).unwrap(),
                ])
                .unwrap(),
            ),
        ),
    )
}

#[test]
fn blockers_open_the_first_failed_check_or_the_pull_request() {
    let request = conflicting_request();
    for (blocker, expected) in [
        (Blocker::Conflict, target("platform/pull/9")),
        (
            Blocker::FailedChecks(failed_checks()),
            target("platform/actions/runs/0"),
        ),
        (Blocker::BehindBase, target("platform/pull/9")),
    ] {
        assert_eq!(blocker.open_target(&request), &expected, "{blocker:?}");
    }
}

#[test]
fn readiness_opens_the_failed_check_when_one_blocks() {
    let request = conflicting_request();
    for (readiness, expected) in [
        (READY, target("platform/pull/9")),
        (
            waiting(vec![WaitReason::ChecksRunning]),
            target("platform/pull/9"),
        ),
        (blocked(vec![Blocker::Conflict]), target("platform/pull/9")),
        (
            blocked(vec![
                Blocker::Conflict,
                Blocker::FailedChecks(failed_checks()),
            ]),
            target("platform/actions/runs/0"),
        ),
    ] {
        assert_eq!(readiness.open_target(&request), &expected, "{readiness:?}");
    }
}

#[test]
fn blockers_are_stored_in_table_order() {
    use Blocker::{BehindBase, Conflict};

    let checks = failed_checks();
    let failed = Blocker::FailedChecks(checks.clone());
    for order in [
        vec![Conflict, failed.clone(), BehindBase],
        vec![Conflict, BehindBase, failed.clone()],
        vec![failed.clone(), Conflict, BehindBase],
        vec![failed.clone(), BehindBase, Conflict],
        vec![BehindBase, Conflict, failed.clone()],
        vec![BehindBase, failed.clone(), Conflict],
    ] {
        assert_eq!(
            Blockers::new(order).unwrap().items(),
            &[Conflict, failed.clone(), BehindBase]
        );
    }

    let other = Blocker::FailedChecks(FailedChecks::new(checks.items()[..1].to_vec()).unwrap());
    let blockers = Blockers::new(vec![failed.clone(), Conflict, other.clone()]).unwrap();
    assert_eq!(blockers.items(), &[Conflict, failed, other]);
}
