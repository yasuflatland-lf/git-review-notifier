use crate::session::Session;
use grn_domain::{
    identity::RepositoryName,
    search::{self, SearchQuery},
    tracking::TrackedPullRequests,
};
use std::{collections::BTreeMap, ops::Range};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepositoryEntry {
    pub repository: RepositoryName,
    pub open_pull_requests: u32,
    pub muted: bool,
    pub matched: Vec<Range<usize>>,
}

pub fn repositories(session: &Session, query: &str) -> Vec<RepositoryEntry> {
    let mut counts = BTreeMap::new();
    if let Some(settings) = &session.settings {
        for (_, repository) in settings.muted_repositories().repositories() {
            counts.insert(repository, (0, true));
        }
    }
    if let Some(snapshot) = session
        .tracked
        .as_ref()
        .and_then(TrackedPullRequests::snapshot)
    {
        for reference in snapshot.pull_requests().keys() {
            counts.entry(reference.repository()).or_insert((0, false)).0 += 1;
        }
    }

    let query = SearchQuery::parse(query);
    let mut entries: Vec<_> = counts
        .into_iter()
        .filter_map(|(repository, (open_pull_requests, muted))| {
            let matched = search::match_repository(repository, &query)?;
            Some(RepositoryEntry {
                repository: repository.clone(),
                open_pull_requests,
                muted,
                matched,
            })
        })
        .collect();
    // Stable sorting keeps RepositoryName order for ties.
    entries.sort_by_cached_key(|entry| {
        (
            entry.repository.owner().to_lowercase(),
            entry.repository.name().to_lowercase(),
        )
    });
    entries
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::with_review_requests;

    fn repo(owner: &str, name: &str) -> RepositoryName {
        RepositoryName::new(owner.into(), name.into()).unwrap()
    }

    #[test]
    fn counts_and_mute_switches_do_not_affect_name_order() {
        assert!(repositories(&Session::default(), "").is_empty());
        let api = repo("acme", "api");
        let web = repo("Acme", "Web");
        let idle = repo("Beta", "docs");
        let mut session = with_review_requests(
            "kai",
            false,
            &[
                (web.clone(), "First"),
                (api.clone(), "Second"),
                (web.clone(), "Third"),
            ],
        );
        let settings = session.settings.as_mut().unwrap();
        let host = settings.account().host().clone();
        settings.mute(host.clone(), idle.clone());
        let mut expected = vec![
            RepositoryEntry {
                repository: api,
                open_pull_requests: 1,
                muted: false,
                matched: vec![],
            },
            RepositoryEntry {
                repository: web.clone(),
                open_pull_requests: 2,
                muted: false,
                matched: vec![],
            },
            RepositoryEntry {
                repository: idle,
                open_pull_requests: 0,
                muted: true,
                matched: vec![],
            },
        ];
        assert_eq!(repositories(&session, ""), expected);
        session.settings.as_mut().unwrap().mute(host, web);
        expected[1].muted = true;
        assert_eq!(repositories(&session, ""), expected);
        expected[1].matched = vec![0..2, 5..8];
        assert_eq!(repositories(&session, "WEB ac"), expected[1..2]);
    }

    #[test]
    fn case_ties_follow_repository_order_even_without_settings() {
        let upper = repo("Acme", "api");
        let lower = repo("acme", "API");
        let mut session = with_review_requests(
            "kai",
            false,
            &[(lower.clone(), "First"), (upper.clone(), "Second")],
        );
        session.settings = None;
        let entries = repositories(&session, "");
        assert_eq!(entries[0].repository, upper);
        assert_eq!(entries[1].repository, lower);
    }
}
