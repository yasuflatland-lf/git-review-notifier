use crate::session::Session;
use grn_domain::{
    attention::ReviewRequestTarget,
    identity::{Account, Actor, ActorKind, Host, Login, PullRequestRef, RepositoryName, Viewer},
    merge_readiness::MergeReadiness,
    open_target::OpenTarget,
    pull_request::{
        CheckRollup, ConflictState, MergeInputs, MergeState, PullRequestSnapshot, Snapshot,
    },
    settings::Settings,
    time::Timestamp,
    tracking::TrackedPullRequests,
};

pub(crate) fn signed_in() -> Session {
    let account = Account::new(Host::new("github.com").unwrap(), Login::new("me").unwrap());
    Session {
        settings: Some(Settings::default_for(account.clone())),
        account: Some(account),
        ..Session::default()
    }
}

pub(crate) fn with_requests(
    author: &str,
    event: bool,
    titles: &[(RepositoryName, &str)],
) -> Session {
    let mut session = signed_in();
    let account = session.account.clone().unwrap();
    let now = Timestamp::new(10);
    let mut requests = Vec::new();
    let mut readiness = std::collections::BTreeMap::new();
    let mut events = std::collections::BTreeMap::new();
    for (i, (repository, title)) in titles.iter().enumerate() {
        let number = u32::try_from(i + 1).unwrap();
        let reference =
            PullRequestRef::new(account.host().clone(), repository.clone(), number).unwrap();
        let url = format!(
            "https://github.com/{}/{}/pull/{number}",
            repository.owner(),
            repository.name()
        );
        let request = PullRequestSnapshot::new(
            reference.clone(),
            (*title).into(),
            OpenTarget::new(&url, account.host()).unwrap(),
            Actor::new(Login::new(author).unwrap(), ActorKind::Human, String::new()),
            false,
            now,
            MergeInputs::new(
                ConflictState::Mergeable,
                MergeState::Clean,
                None,
                CheckRollup::Passing,
            ),
        )
        .with_reviews(vec![ReviewRequestTarget::Me], vec![]);
        requests.push(request);
        readiness.insert(
            reference.clone(),
            MergeReadiness::Ready {
                non_required_check_failed: false,
            },
        );
        if event {
            events.insert(reference, now);
        }
    }
    let mut tracked = TrackedPullRequests::new(account.clone());
    tracked
        .record_sync(
            Snapshot::new(now, Viewer::new(account), requests).unwrap(),
            readiness,
            events,
        )
        .unwrap();
    session.tracked = Some(tracked);
    session
}
