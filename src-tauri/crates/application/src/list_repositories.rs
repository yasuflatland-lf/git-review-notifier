use crate::session::Session;
pub use pr_nudger_domain::repository_list::RepositoryEntry;
use pr_nudger_domain::{repository_list::repository_list, search::SearchQuery};

pub fn repositories(session: &Session, query: &str) -> Vec<RepositoryEntry> {
    let Some(signed_in) = session.signed_in() else {
        return Vec::new();
    };
    let snapshot = session.snapshot();
    let muted = signed_in.settings().muted_repositories();
    let query = SearchQuery::parse(query);
    repository_list(snapshot, muted, &query)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::with_review_requests;
    use pr_nudger_domain::{
        identity::{Host, RepositoryName},
        marked_text::MarkedText,
    };

    fn repo(owner: &str, name: &str) -> RepositoryName {
        RepositoryName::new(owner.into(), name.into()).unwrap()
    }

    #[test]
    fn a_query_filters_the_list_and_marks_the_match() {
        assert!(repositories(&crate::testing::logged_out(), "").is_empty());
        let web = repo("Acme", "Web");
        let mut session = with_review_requests(
            "kai",
            false,
            &[(repo("acme", "api"), "First"), (web.clone(), "Second")],
        );
        let settings = session.signed_in_mut().unwrap().settings_mut();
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
