use crate::{
    build_display::panel_state,
    session::{Session, SignedIn},
    view_state::PanelState,
};
use pr_nudger_domain::{
    display::Entry,
    identity::{Account, Actor, ActorKind, Host, Login, PullRequestRef, RepositoryName, Viewer},
    language::{Locale, ShippedLocales},
    merge_readiness::MergeReadiness,
    open_target::OpenTarget,
    pull_request::{
        CheckRollup, ConflictState, MergeInputs, MergeState, PullRequestSnapshot,
        ReviewRequestTarget, Snapshot,
    },
    settings::{AccessScope, Settings},
    time::Timestamp,
};

pub(crate) fn english() -> ShippedLocales {
    ShippedLocales::new(vec!["en".into()]).unwrap()
}

pub(crate) fn logged_out() -> Session {
    Session::new(english())
}

pub(crate) fn signed_in_for(account: Account, locales: ShippedLocales) -> Session {
    Session::restored(
        locales,
        SignedIn::new(
            Settings::default_for(account),
            None,
            AccessScope::PrivateIncluded,
            None,
        ),
    )
}

pub(crate) fn signed_in() -> Session {
    signed_in_with_locales(english())
}

pub(crate) fn signed_in_with_locales(locales: ShippedLocales) -> Session {
    let account = Account::new(Host::new("github.com").unwrap(), Login::new("me").unwrap());
    signed_in_for(account, locales)
}

pub(crate) const READY: MergeReadiness = MergeReadiness::Ready {
    non_required_check_failed: false,
};

pub(crate) fn request(
    repository: RepositoryName,
    number: u32,
    author: &str,
    title: &str,
) -> PullRequestSnapshot {
    let host = Host::new("github.com").unwrap();
    let url = format!(
        "https://github.com/{}/{}/pull/{number}",
        repository.owner(),
        repository.name()
    );
    PullRequestSnapshot::new(
        PullRequestRef::new(host.clone(), repository, number).unwrap(),
        title.into(),
        OpenTarget::new(&url, &host).unwrap(),
        Actor::new(Login::new(author).unwrap(), ActorKind::Human, String::new()),
        false,
        Timestamp::new(10),
        MergeInputs::new(
            ConflictState::Mergeable,
            MergeState::Clean,
            None,
            CheckRollup::Passing,
        ),
    )
}

pub(crate) fn with_requests(
    requests: Vec<PullRequestSnapshot>,
    readiness: MergeReadiness,
    event: bool,
) -> Session {
    let mut session = signed_in();
    let account = session.signed_in().unwrap().account().clone();
    let now = Timestamp::new(10);
    let references = requests.iter().map(|pr| pr.reference().clone());
    let readiness = references.clone().map(|r| (r, readiness.clone())).collect();
    let events = references.filter(|_| event).map(|r| (r, now)).collect();
    let tracked = session.signed_in_mut().unwrap().tracked_mut();
    tracked
        .record_sync(
            Snapshot::new(now, Viewer::new(account), requests).unwrap(),
            readiness,
            events,
        )
        .unwrap();
    session
}

pub(crate) fn with_review_requests(
    author: &str,
    event: bool,
    titles: &[(RepositoryName, &str)],
) -> Session {
    let requests = titles
        .iter()
        .enumerate()
        .map(|(i, (repository, title))| {
            let number = u32::try_from(i + 1).unwrap();
            request(repository.clone(), number, author, title)
                .with_reviews(vec![ReviewRequestTarget::Me], vec![])
        })
        .collect();
    with_requests(requests, READY, event)
}

pub(crate) fn with_request(author: &str, event: bool) -> Session {
    with_review_requests(author, event, &[(repository(), "Fix retry")])
}

pub(crate) fn repository() -> RepositoryName {
    RepositoryName::new("acme".into(), "api".into()).unwrap()
}

pub(crate) fn panel(session: &Session) -> PanelState {
    panel_state(
        session,
        &Locale::new("en", session.shipped_locales()).unwrap(),
    )
}

pub(crate) fn first_row_shows_dot(session: &Session) -> bool {
    let state = panel(session);
    let first = &state
        .tree
        .to_do()
        .iter()
        .chain(state.tree.watching())
        .next()
        .unwrap()
        .entries()[0];
    matches!(first, Entry::Row(row) if row.new_activity())
}
