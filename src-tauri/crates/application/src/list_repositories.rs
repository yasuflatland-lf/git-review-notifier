use crate::session::Session;
pub use grn_domain::repository_list::RepositoryEntry;
use grn_domain::{
    attention::MutedRepositories, repository_list::repository_list, search::SearchQuery,
    settings::Settings, tracking::TrackedPullRequests,
};

pub fn repositories(session: &Session, query: &str) -> Vec<RepositoryEntry> {
    let snapshot = session
        .tracked
        .as_ref()
        .and_then(TrackedPullRequests::snapshot);
    let empty = MutedRepositories::default();
    let muted = session
        .settings
        .as_ref()
        .map_or(&empty, Settings::muted_repositories);
    let query = SearchQuery::parse(query);
    repository_list(snapshot, muted, &query)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::with_review_requests;
    use grn_domain::{
        identity::{Host, RepositoryName},
        marked_text::MarkedText,
    };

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
                host: Host::new("github.com").unwrap(),
                repository: web,
                open_pull_requests: 1,
                muted: false,
                name: MarkedText::new("Acme/Web".into(), vec![0..2, 5..8]).unwrap(),
            }]
        );
    }
}
