use grn_domain::{
    attention::MutedRepositories,
    identity::{Account, Actor, ActorKind, Host, Login, PullRequestRef, RepositoryName, Viewer},
    marked_text::MarkedText,
    open_target::OpenTarget,
    pull_request::{
        CheckRollup, ConflictState, MergeInputs, MergeState, PullRequestSnapshot, Snapshot,
    },
    repository_list::{RepositoryEntry, repository_list},
    search::SearchQuery,
    time::Timestamp,
};

fn host() -> Host {
    Host::new("github.com").unwrap()
}

fn repo(owner: &str, name: &str) -> RepositoryName {
    RepositoryName::new(owner.into(), name.into()).unwrap()
}

fn request(repository: &RepositoryName, number: u32) -> PullRequestSnapshot {
    let url = format!(
        "https://github.com/{}/pull/{number}",
        repository.full_name()
    );
    PullRequestSnapshot::new(
        PullRequestRef::new(host(), repository.clone(), number).unwrap(),
        "Update".into(),
        OpenTarget::new(&url, &host()).unwrap(),
        Actor::new(Login::new("me").unwrap(), ActorKind::Human, String::new()),
        false,
        Timestamp::new(1),
        MergeInputs::new(
            ConflictState::Mergeable,
            MergeState::Clean,
            None,
            CheckRollup::None,
        ),
    )
}

#[test]
fn lists_muted_and_open_repositories_in_name_order() {
    let api = repo("acme", "api");
    let web = repo("Acme", "Web");
    let docs = repo("Beta", "docs");
    let snapshot = Snapshot::new(
        Timestamp::new(2),
        Viewer::new(Account::new(host(), Login::new("me").unwrap())),
        vec![request(&api, 1), request(&web, 1), request(&web, 2)],
    )
    .unwrap();
    let muted = MutedRepositories::new(vec![(host(), docs.clone())]).unwrap();
    let empty = SearchQuery::parse("");
    let web_entry = RepositoryEntry {
        host: host(),
        repository: web,
        name: MarkedText::new("Acme/Web".into(), vec![]).unwrap(),
        open_pull_requests: 2,
        muted: false,
    };
    assert_eq!(
        repository_list(Some(&snapshot), &muted, &empty),
        [
            RepositoryEntry {
                host: host(),
                repository: api,
                name: MarkedText::new("acme/api".into(), vec![]).unwrap(),
                open_pull_requests: 1,
                muted: false,
            },
            web_entry.clone(),
            RepositoryEntry {
                host: host(),
                repository: docs,
                name: MarkedText::new("Beta/docs".into(), vec![]).unwrap(),
                open_pull_requests: 0,
                muted: true,
            },
        ]
    );
    assert_eq!(
        repository_list(Some(&snapshot), &muted, &SearchQuery::parse("WEB ac")),
        [RepositoryEntry {
            name: MarkedText::new("Acme/Web".into(), vec![0..2, 5..8]).unwrap(),
            ..web_entry
        }]
    );
    assert!(repository_list(None, &MutedRepositories::default(), &empty).is_empty());
}

#[test]
fn case_ties_keep_repository_order() {
    let muted = MutedRepositories::new(vec![
        (host(), repo("acme", "API")),
        (host(), repo("Acme", "api")),
    ])
    .unwrap();
    let entries = repository_list(None, &muted, &SearchQuery::parse(""));
    let names: Vec<_> = entries.iter().map(|entry| entry.name.text()).collect();
    assert_eq!(names, ["Acme/api", "acme/API"]);
}
