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

fn blocked(items: Vec<Blocker>) -> MergeReadiness {
    MergeReadiness::Blocked(Blockers::new(items).unwrap())
}

fn waiting(items: Vec<WaitReason>) -> MergeReadiness {
    MergeReadiness::Waiting(WaitReasons::new(items).unwrap())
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
            "unknown conflict without history waits for computation",
            MergeInputs::new(ConflictState::Unknown, Behind, approved, Passing),
            false,
            None,
            waiting(vec![Computing]),
        ),
        (
            "unknown merge state preserves the previous ready flag",
            MergeInputs::new(Conflicting, MergeState::Unknown, required, Pending),
            true,
            Some(&unstable),
            unstable.clone(),
        ),
        (
            "unknown merge state without history waits for computation",
            MergeInputs::new(Conflicting, MergeState::Unknown, approved, Passing),
            false,
            None,
            waiting(vec![Computing]),
        ),
        (
            "both unknown without history waits for computation",
            MergeInputs::new(
                ConflictState::Unknown,
                MergeState::Unknown,
                approved,
                Passing,
            ),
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
            "dirty",
            MergeInputs::new(Mergeable, Dirty, approved, Passing),
            false,
            None,
            blocked(vec![Conflict]),
        ),
        (
            "conflicting and dirty give one conflict",
            MergeInputs::new(Conflicting, Dirty, approved, Passing),
            false,
            None,
            blocked(vec![Conflict]),
        ),
        (
            "dirty with failed checks",
            MergeInputs::new(Conflicting, Dirty, approved, Failing(failed_checks())),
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
            "behind base with failed checks",
            MergeInputs::new(Mergeable, Behind, approved, Failing(failed_checks())),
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
            "conflict precedes behind base",
            MergeInputs::new(Conflicting, Behind, approved, Pending),
            false,
            None,
            blocked(vec![Conflict, BehindBase]),
        ),
        (
            "more approvals needed",
            MergeInputs::new(Mergeable, Clean, required, Passing),
            false,
            None,
            waiting(vec![MoreApprovalsNeeded]),
        ),
        (
            "changes requested is not more approvals needed",
            MergeInputs::new(
                Mergeable,
                Blocked,
                Some(ReviewDecision::ChangesRequested),
                Passing,
            ),
            false,
            None,
            waiting(vec![Unknown]),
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
            "draft overrides unstable",
            MergeInputs::new(Mergeable, Unstable, approved, Passing),
            true,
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
            ready.clone(),
        ),
        (
            "failed checks alone do not block",
            MergeInputs::new(Mergeable, Clean, approved, Failing(failed_checks())),
            false,
            None,
            ready,
        ),
        (
            "unstable with failed checks",
            MergeInputs::new(Mergeable, Unstable, approved, Failing(failed_checks())),
            false,
            None,
            unstable.clone(),
        ),
        (
            "unstable alone sets the non-required check flag",
            MergeInputs::new(Mergeable, Unstable, approved, CheckRollup::None),
            false,
            None,
            unstable.clone(),
        ),
    ];

    for (name, inputs, is_draft, previous, expected) in cases {
        assert_eq!(evaluate(&inputs, is_draft, previous), expected, "{name}");
    }
}

#[test]
fn blockers_open_the_first_failed_check_or_the_pull_request() {
    let host = Host::new("github.com").unwrap();
    let repo = RepositoryName::new("acme".into(), "platform".into()).unwrap();
    let request = PullRequestSnapshot::new(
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
    );

    for (blocker, expected) in [
        (Blocker::Conflict, target("pull/9")),
        (
            Blocker::FailedChecks(failed_checks()),
            target("actions/runs/0"),
        ),
        (Blocker::BehindBase, target("pull/9")),
    ] {
        assert_eq!(blocker.open_target(&request), expected, "{blocker:?}");
    }
}
