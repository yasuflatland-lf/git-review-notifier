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
    fn a_query_filters_the_list_and_marks_the_match() {
        assert!(repositories(&Session::default(), "").is_empty());
        let web = repo("Acme", "Web");
        let mut session = with_review_requests(
            "kai",
            false,
            &[(repo("acme", "api"), "First"), (web.clone(), "Second")],
        );
        let settings = session.settings.as_mut().unwrap();
        settings.mute(settings.account().host().clone(), repo("Beta", "docs"));

        assert_eq!(
            repositories(&session, "WEB ac"),
            [RepositoryEntry {
                repository: web,
                open_pull_requests: 1,
                muted: false,
                matched: vec![0..2, 5..8],
            }]
        );
    }
}
