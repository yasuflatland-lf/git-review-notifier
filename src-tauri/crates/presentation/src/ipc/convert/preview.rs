use super::text::utf16;
use crate::ipc::dto::{PatternOutcomeDto, PatternPreviewDto, PreviewGroupDto, TemplateErrorDto};
use pr_nudger_application::preview_pattern::{PatternPreviewState, PreviewOutcome};
use pr_nudger_domain::{display::PreviewRows, grouping::TemplateError};

impl From<TemplateError> for TemplateErrorDto {
    fn from(value: TemplateError) -> Self {
        match value {
            TemplateError::MissingId => Self::MissingId,
            TemplateError::DuplicateSlot(_) => Self::DuplicateSlot,
            TemplateError::TotalWithoutN => Self::TotalWithoutN,
            TemplateError::NothingBeforeId => Self::NothingBeforeId,
            TemplateError::UnknownSlot(_) => Self::UnknownSlot,
        }
    }
}

// Preview includes every matching snapshot entry, even when the panel filters it out.
impl From<&PreviewRows> for PreviewGroupDto {
    fn from(group: &PreviewRows) -> Self {
        Self {
            key: group.key.name().into(),
            label: group.key.display().into(),
            count: group.rows.len(),
            repository: group.shared_repository.as_ref().map(Into::into),
            members: group.rows.iter().map(Into::into).collect(),
        }
    }
}

impl From<&PatternPreviewState> for PatternPreviewDto {
    fn from(preview: &PatternPreviewState) -> Self {
        let slots = preview
            .slots
            .iter()
            .map(|(_, range)| utf16(&preview.source, range))
            .collect();
        let outcome = match &preview.outcome {
            PreviewOutcome::Rejected(error) => PatternOutcomeDto::Rejected {
                error: error.clone().into(),
            },
            PreviewOutcome::Result { groups, unmatched } => PatternOutcomeDto::Result {
                groups: groups.iter().map(Into::into).collect(),
                unmatched: *unmatched,
            },
        };
        Self { slots, outcome }
    }
}
