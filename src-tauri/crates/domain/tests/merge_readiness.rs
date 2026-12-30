use grn_domain::{
    identity::{Actor, ActorKind, Host, Login, PullRequestRef, RepositoryName},
    merge_readiness::*,
    open_target::OpenTarget,
    pull_request::*,
    time::Timestamp,
};

fn target(path: &str) -> OpenTarget {
    OpenTarget::new(
        &format!("https://github.com/acme/platform/{path}"),
        &Host::new("github.com").unwrap(),
    )
    .unwrap()
}

fn failed_checks() -> FailedChecks {
    let checks = ["build", "lint", "test", "docs", "package"]
        .into_iter()
        .enumerate()
        .map(|(index, name)| {
            FailedCheck::new(name.into(), target(&format!("actions/runs/{index}"))).unwrap()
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

fn blocked(items: Vec<Blocker>) -> MergeReadiness {
    MergeReadiness::Blocked(Blockers::new(items).unwrap())
}

fn waiting(items: Vec<WaitReason>) -> MergeReadiness {
    MergeReadiness::Waiting(WaitReasons::new(items).unwrap())
}

#[test]
fn single_wait_reason() {
    let reasons = WaitReasons::single(WaitReason::Computing);
    assert_eq!(reasons.items(), &[WaitReason::Computing]);
}

#[test]
fn evaluates_merge_readiness_in_specification_order() {
    use Blocker::{BehindBase, Conflict};
    use CheckRollup::{Failing, Passing, Pending};
    use ConflictState::{Conflicting, Mergeable};
    use MergeState::{Behind, Blocked, Clean, Dirty, Unstable};
    use WaitReason::*;

    let approved = Some(ReviewDecision::Approved);
    let required = Some(ReviewDecision::ReviewRequired);
    let ready = MergeReadiness::Ready {
        non_required_check_failed: false,
    };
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
            ready,
        ),
        (
            "unstable alone sets the non-required check flag",
            MergeInputs::new(Mergeable, Unstable, approved, CheckRollup::None),
            false,
            None,
            unstable,
        ),
    ];

    for (name, inputs, is_draft, previous, expected) in cases {
        assert_eq!(
            evaluate(&inputs, is_draft, previous),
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
fn every_input_follows_the_evaluation_order() {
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
                        assert_evaluation_order(&inputs, is_draft);
                    }
                }
            }
        }
    }
}

fn assert_evaluation_order(inputs: &MergeInputs, is_draft: bool) {
    use MergeState::{Behind, Blocked, Clean, Dirty, HasHooks, Unstable};
    use WaitReason::*;

    let c = inputs.conflict_state();
    let s = inputs.merge_state();
    let d = inputs.review_decision();
    let r = inputs.check_rollup();
    let history = blocked(vec![Blocker::BehindBase]);
    let without_history = evaluate(inputs, is_draft, None);
    let with_history = evaluate(inputs, is_draft, Some(&history));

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

        let conflict = c == ConflictState::Conflicting || s == Dirty;
        let failed = s == Blocked && matches!(r, CheckRollup::Failing(_));
        assert_eq!(
            matches!(result, MergeReadiness::Blocked(_)),
            conflict || failed || s == Behind,
            "{case}"
        );
        if let MergeReadiness::Blocked(blockers) = result {
            let items = blockers.items();
            assert_eq!(items.contains(&Blocker::Conflict), conflict, "{case}");
            assert_eq!(items.contains(&Blocker::BehindBase), s == Behind, "{case}");
            let checks = items.iter().find_map(|item| match item {
                Blocker::FailedChecks(checks) => Some(checks),
                Blocker::Conflict | Blocker::BehindBase => None,
            });
            assert_eq!(checks.is_some(), failed, "{case}");
            if let (Some(actual), CheckRollup::Failing(original)) = (checks, r) {
                assert_eq!(actual.items().len(), 5, "{case}");
                assert_eq!(actual.items(), original.items(), "{case}");
            }
            let rank = |item: &Blocker| match item {
                Blocker::Conflict => 0,
                Blocker::FailedChecks(_) => 1,
                Blocker::BehindBase => 2,
            };
            assert!(
                items.is_sorted_by(|a, b| rank(a) < rank(b)),
                "{case}: {items:?}"
            );
            continue;
        }

        let approvals = d == Some(ReviewDecision::ReviewRequired);
        let pending = matches!(r, CheckRollup::Pending);
        let draft = is_draft || s == MergeState::Draft;
        let known_wait = approvals || pending || draft;
        assert_eq!(
            matches!(result, MergeReadiness::Waiting(_)),
            known_wait || s == Blocked,
            "{case}"
        );
        if let MergeReadiness::Waiting(reasons) = result {
            let items = reasons.items();
            assert_eq!(items.contains(&MoreApprovalsNeeded), approvals, "{case}");
            assert_eq!(items.contains(&ChecksRunning), pending, "{case}");
            assert_eq!(items.contains(&Draft), draft, "{case}");
            assert_eq!(
                items.contains(&Unknown),
                s == Blocked && !known_wait,
                "{case}"
            );
            if items.contains(&Unknown) {
                assert_eq!(items, &[Unknown], "{case}");
            }
            assert!(!items.contains(&Computing), "{case}");
            let rank = |reason: &WaitReason| match reason {
                MoreApprovalsNeeded => 0,
                ChecksRunning => 1,
                Draft => 2,
                Unknown => 3,
                Computing => 4,
            };
            assert!(
                items.is_sorted_by(|a, b| rank(a) < rank(b)),
                "{case}: {items:?}"
            );
            continue;
        }

        let MergeReadiness::Ready {
            non_required_check_failed,
        } = result
        else {
            panic!("expected ready for {case}");
        };
        assert_eq!(*non_required_check_failed, s == Unstable, "{case}");
        assert!(matches!(s, Clean | HasHooks | Unstable), "{case}");
    }
}

fn pull_request() -> PullRequestSnapshot {
    let host = Host::new("github.com").unwrap();
    let repo = RepositoryName::new("acme".into(), "platform".into()).unwrap();
    PullRequestSnapshot::new(
        PullRequestRef::new(host, repo, 9).unwrap(),
        "Update dependencies".into(),
        target("pull/9"),
        Actor::new(Login::new("sora").unwrap(), ActorKind::Human, String::new()),
        false,
        Timestamp::new(1),
        MergeInputs::new(
            ConflictState::Conflicting,
            MergeState::Blocked,
            None,
            CheckRollup::Failing(
                FailedChecks::new(vec![
                    FailedCheck::new("other".into(), target("actions/runs/100")).unwrap(),
                ])
                .unwrap(),
            ),
        ),
    )
}

#[test]
fn blockers_open_the_first_failed_check_or_the_pull_request() {
    let request = pull_request();
    for (blocker, expected) in [
        (Blocker::Conflict, target("pull/9")),
        (
            Blocker::FailedChecks(failed_checks()),
            target("actions/runs/0"),
        ),
        (Blocker::BehindBase, target("pull/9")),
    ] {
        assert_eq!(blocker.open_target(&request), &expected, "{blocker:?}");
    }
}

#[test]
fn readiness_opens_the_failed_check_when_one_blocks() {
    let request = pull_request();
    for (readiness, expected) in [
        (
            MergeReadiness::Ready {
                non_required_check_failed: false,
            },
            target("pull/9"),
        ),
        (waiting(vec![WaitReason::ChecksRunning]), target("pull/9")),
        (blocked(vec![Blocker::Conflict]), target("pull/9")),
        (
            blocked(vec![
                Blocker::Conflict,
                Blocker::FailedChecks(failed_checks()),
            ]),
            target("actions/runs/0"),
        ),
    ] {
        assert_eq!(readiness.open_target(&request), &expected, "{readiness:?}");
    }
}

#[test]
fn blocker_rank_follows_the_specification_table() {
    assert_eq!(Blocker::Conflict.rank(), 0);
    assert_eq!(Blocker::FailedChecks(failed_checks()).rank(), 1);
    assert_eq!(Blocker::BehindBase.rank(), 2);
}
