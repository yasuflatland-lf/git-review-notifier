use crate::session::Session;
use grn_domain::grouping::{self, PatternPreview};

pub fn preview(session: &Session, source: &str) -> PatternPreview {
    let mut titles = Vec::new();
    if let Some(snapshot) = session
        .tracked
        .as_ref()
        .and_then(|tracked| tracked.snapshot())
    {
        titles.extend(
            snapshot
                .pull_requests()
                .iter()
                .map(|(reference, request)| (reference.clone(), request.title().to_owned())),
        );
    }
    grouping::preview(source, &titles)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::with_requests;
    use grn_domain::{grouping::TemplateError, identity::RepositoryName, search::SearchQuery};

    #[test]
    fn preview_uses_snapshot_order_even_for_hidden_requests() {
        let repo = RepositoryName::new("acme".into(), "api".into()).unwrap();
        let mut session = with_requests(
            "me",
            false,
            &[
                (repo.clone(), "Fix-3"),
                (repo.clone(), "Fix-1"),
                (repo, "Other"),
            ],
        );
        session.query = SearchQuery::parse("missing");
        let PatternPreview::Result { groups, unmatched } = preview(&session, "Fix-{id}") else {
            panic!("valid template")
        };
        assert_eq!(unmatched, 1);
        assert_eq!(
            groups
                .iter()
                .map(|group| group.key.name())
                .collect::<Vec<_>>(),
            ["Fix-3", "Fix-1"]
        );
    }

    #[test]
    fn preview_still_checks_the_template_without_a_snapshot() {
        let session = Session::default();
        assert_eq!(
            preview(&session, "{id}"),
            PatternPreview::Rejected(TemplateError::NothingBeforeId)
        );
        assert_eq!(
            preview(&session, "Fix-{id}"),
            PatternPreview::Result {
                groups: vec![],
                unmatched: 0
            }
        );
    }
}
