use crate::fixtures::{actor, check_failure, reference};
use pr_nudger_domain::{
    activity::{AbsenceSummary, ApprovalStatus, Ownership},
    attention::Action,
    identity::Actor,
    merge_readiness::Blocker,
    notification::{ActivityDetail, Headline, NotificationContent as Content, ReviewRequestScope},
    update::AppVersion,
};

fn activity(actions: Vec<(Actor, Action)>) -> Content {
    Content::PullRequestActivity {
        reference: reference("api", 1),
        title: "Fix".into(),
        actions,
        detail: ActivityDetail::CommentCount(1),
    }
}

fn blocked(blocker: Blocker, approval: ApprovalStatus) -> Content {
    Content::BecameBlocked {
        reference: reference("api", 1),
        title: "Fix".into(),
        blocker,
        approval,
    }
}

fn merged(by: Option<Actor>, ownership: Ownership) -> Content {
    Content::Merged {
        reference: reference("api", 1),
        title: "Fix".into(),
        by,
        ownership,
    }
}

fn closed(by: Option<Actor>) -> Content {
    Content::Closed {
        reference: reference("api", 1),
        title: "Fix".into(),
        by,
    }
}

#[test]
fn headline_for_each_notification() {
    let mika = actor("mika");
    let ken = actor("ken");
    let first = (mika.clone(), Action::ChangesRequested);
    let second = (ken.clone(), Action::Replied);
    let summary = AbsenceSummary::new(6).unwrap();
    let version = AppVersion::parse("0.3.0").unwrap();
    let cases = [
        (
            activity(vec![first.clone()]),
            Some(Headline::Acted {
                actor: &mika,
                action: Action::ChangesRequested,
            }),
        ),
        (
            activity(vec![first.clone(), second.clone()]),
            Some(Headline::TwoActed {
                first: (&mika, Action::ChangesRequested),
                second: (&ken, Action::Replied),
            }),
        ),
        (
            activity(vec![first, second, (actor("sora"), Action::Replied)]),
            Some(Headline::ActedWithOthers {
                actor: &mika,
                others: 2,
            }),
        ),
        (activity(vec![]), None),
        (
            Content::ReviewRequests {
                actor: ken.clone(),
                count: 3,
                scope: ReviewRequestScope::Repositories(2),
            },
            Some(Headline::Acted {
                actor: &ken,
                action: Action::ReviewRequested,
            }),
        ),
        (
            Content::BecameMergeable {
                reference: reference("api", 1),
                title: "Fix".into(),
            },
            Some(Headline::BecameMergeable),
        ),
        (
            blocked(
                Blocker::FailedChecks(check_failure()),
                ApprovalStatus::BeforeApproval,
            ),
            Some(Headline::ChecksFailed),
        ),
        (
            blocked(Blocker::Conflict, ApprovalStatus::BeforeApproval),
            Some(Headline::Conflicts),
        ),
        (
            blocked(Blocker::Conflict, ApprovalStatus::Approved),
            Some(Headline::NoLongerMergeable),
        ),
        (
            merged(Some(mika.clone()), Ownership::Viewer),
            Some(Headline::MergedBy(&mika)),
        ),
        (merged(None, Ownership::Viewer), Some(Headline::Merged)),
        (
            merged(Some(mika.clone()), Ownership::Other(ken.clone())),
            Some(Headline::OtherAuthorMerged(&ken)),
        ),
        (closed(Some(mika.clone())), Some(Headline::ClosedBy(&mika))),
        (closed(Some(actor("ci[bot]"))), Some(Headline::Closed)),
        (
            Content::MoreDepartures(3),
            Some(Headline::MoreDepartures(3)),
        ),
        (
            Content::AbsenceSummary(summary.clone()),
            Some(Headline::AbsenceSummary(&summary)),
        ),
        (
            Content::UpdateAvailable(version.clone()),
            Some(Headline::UpdateAvailable(&version)),
        ),
    ];
    for (content, expected) in cases {
        assert_eq!(content.headline(), expected, "{content:?}");
    }
}

#[test]
fn activity_names_at_most_two_people_in_stored_order() {
    let actions = ["mika", "ken", "sora", "lee", "pat"].map(|name| (actor(name), Action::Replied));
    for n in 0..=5 {
        let content = activity(actions[..n].to_vec());
        let expected = match n {
            0 => None,
            1 => Some(Headline::Acted {
                actor: &actions[0].0,
                action: Action::Replied,
            }),
            2 => Some(Headline::TwoActed {
                first: (&actions[0].0, Action::Replied),
                second: (&actions[1].0, Action::Replied),
            }),
            _ => Some(Headline::ActedWithOthers {
                actor: &actions[0].0,
                others: n - 1,
            }),
        };
        assert_eq!(content.headline(), expected, "{n} actors");
    }
}

#[test]
fn departures_name_a_person_or_the_other_author() {
    let person = actor("mika");
    let author = actor("ken");
    for (by, merge, close) in [
        (None, Headline::Merged, Headline::Closed),
        (Some(actor("ci[bot]")), Headline::Merged, Headline::Closed),
        (
            Some(person.clone()),
            Headline::MergedBy(&person),
            Headline::ClosedBy(&person),
        ),
    ] {
        assert_eq!(
            merged(by.clone(), Ownership::Viewer).headline(),
            Some(merge)
        );
        assert_eq!(
            merged(by.clone(), Ownership::Other(author.clone())).headline(),
            Some(Headline::OtherAuthorMerged(&author))
        );
        assert_eq!(closed(by).headline(), Some(close));
    }
}

#[test]
fn blocker_headlines_before_and_after_approval() {
    for (blocker, before) in [
        (Blocker::Conflict, Headline::Conflicts),
        (
            Blocker::FailedChecks(check_failure()),
            Headline::ChecksFailed,
        ),
        (Blocker::BehindBase, Headline::NoLongerMergeable),
    ] {
        for (approval, expected) in [
            (ApprovalStatus::BeforeApproval, before),
            (ApprovalStatus::Approved, Headline::NoLongerMergeable),
        ] {
            let content = blocked(blocker.clone(), approval);
            assert_eq!(content.headline(), Some(expected), "{content:?}");
        }
    }
}
