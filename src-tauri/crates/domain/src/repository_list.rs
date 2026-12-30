use std::collections::BTreeMap;

use crate::{
    attention::MutedRepositories,
    display::MarkedText,
    identity::{Host, RepositoryName},
    pull_request::Snapshot,
    search::{self, SearchQuery},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepositoryEntry {
    pub host: Host,
    pub repository: RepositoryName,
    /// `repository.full_name()` with the query's matches marked.
    pub name: MarkedText,
    pub open_pull_requests: u32,
    pub muted: bool,
}

/// Every repository that is muted or has a pull request in the snapshot, kept when it matches the query,
/// in `alphabetical_key` order. Repositories that tie keep the order of (`Host`, `RepositoryName`).
pub fn repository_list(
    snapshot: Option<&Snapshot>,
    muted: &MutedRepositories,
    query: &SearchQuery,
) -> Vec<RepositoryEntry> {
    let mut counts = BTreeMap::new();
    for (host, repository) in muted.repositories() {
        counts.insert((host, repository), (0, true));
    }
    if let Some(snapshot) = snapshot {
        for reference in snapshot.pull_requests().keys() {
            let key = (reference.host(), reference.repository());
            counts.entry(key).or_insert((0, false)).0 += 1;
        }
    }

    let mut entries: Vec<_> = counts
        .into_iter()
        .filter_map(|((host, repository), (open_pull_requests, muted))| {
            let text = repository.full_name();
            let ranges = search::match_text(&text, query)?;
            Some(RepositoryEntry {
                host: host.clone(),
                repository: repository.clone(),
                name: MarkedText::new(text, ranges).ok()?,
                open_pull_requests,
                muted,
            })
        })
        .collect();
    entries.sort_by_cached_key(|entry| entry.repository.alphabetical_key());
    entries
}
