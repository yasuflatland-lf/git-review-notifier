use crate::session::Session;
use grn_domain::{
    attention::MutedRepositories,
    display::{self, PreviewRows},
    grouping::{self, PatternPreview, PatternTemplate, Slot, TemplateError},
    tracking::TrackedPullRequests,
};

use std::ops::Range;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PatternPreviewState {
    pub source: String,
    /// Byte ranges from `PatternTemplate::slots` into `source`.
    pub slots: Vec<(Slot, Range<usize>)>,
    pub outcome: PreviewOutcome,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PreviewOutcome {
    Rejected(TemplateError),
    Result {
        groups: Vec<PreviewRows>,
        unmatched: u32,
    },
}

pub fn preview(session: &Session, source: &str) -> PatternPreviewState {
    let titles: Vec<_> = session
        .tracked
        .as_ref()
        .and_then(TrackedPullRequests::snapshot)
        .into_iter()
        .flat_map(|snapshot| snapshot.pull_requests())
        .map(|(reference, request)| (reference.clone(), request.title().to_owned()))
        .collect();
    let outcome = match grouping::preview(source, &titles) {
        PatternPreview::Rejected(error) => PreviewOutcome::Rejected(error),
        PatternPreview::Result { groups, unmatched } => {
            let empty = MutedRepositories::default();
            let muted = session
                .settings
                .as_ref()
                .map_or(&empty, |settings| settings.muted_repositories());
            let groups = session.tracked.as_ref().map_or_else(Vec::new, |tracked| {
                groups
                    .iter()
                    .map(|group| display::preview_rows(group, tracked, muted))
                    .collect()
            });
            PreviewOutcome::Result { groups, unmatched }
        }
    };
    PatternPreviewState {
        source: source.into(),
        slots: PatternTemplate::slots(source),
        outcome,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::with_review_requests;
    use grn_domain::{identity::RepositoryName, search::SearchQuery};

    #[test]
    fn preview_uses_snapshot_order_even_for_hidden_requests() {
        let repo = RepositoryName::new("acme".into(), "api".into()).unwrap();
        let mut session = with_review_requests(
            "me",
            false,
            &[
                (repo.clone(), "Fix-3"),
                (repo.clone(), "Fix-1"),
                (repo, "Other"),
            ],
        );
        session.query = SearchQuery::parse("missing");
        let state = preview(&session, "Fix-{id}");
        assert_eq!(state.source, "Fix-{id}");
        assert_eq!(state.slots, [(Slot::Id, 4..8)]);
        let PreviewOutcome::Result { groups, unmatched } = state.outcome else {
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
            PatternPreviewState {
                source: "{id}".into(),
                slots: vec![(Slot::Id, 0..4)],
                outcome: PreviewOutcome::Rejected(TemplateError::NothingBeforeId),
            }
        );
        assert_eq!(
            preview(&session, "Fix-{id}"),
            PatternPreviewState {
                source: "Fix-{id}".into(),
                slots: vec![(Slot::Id, 4..8)],
                outcome: PreviewOutcome::Result {
                    groups: vec![],
                    unmatched: 0
                },
            }
        );
    }
}
