use crate::ipc::dto::{
    AccessScopeDto, AttentionCategoryDto, CollapseKeyDto, LanguagePreferenceDto, ModifierDto,
    PatternKindDto, PatternRuleDto, RepositoryNameDto, SectionKeyDto, ShortcutDto,
    ShortcutErrorDto, ViewDto,
};
use grn_domain::{
    attention::AttentionCategory,
    error::ValueError,
    grouping::{GroupKey, PatternKind, PatternRule},
    identity::RepositoryName,
    language::{LanguagePreference, Locale, ShippedLocales},
    section::SectionKey,
    settings::{AccessScope, CollapseKey, Modifier, Shortcut, View},
};

impl From<AccessScopeDto> for AccessScope {
    fn from(value: AccessScopeDto) -> Self {
        match value {
            AccessScopeDto::PrivateIncluded => Self::PrivateIncluded,
            AccessScopeDto::PublicOnly => Self::PublicOnly,
        }
    }
}

impl From<ViewDto> for View {
    fn from(value: ViewDto) -> Self {
        match value {
            ViewDto::ForYou => Self::ForYou,
            ViewDto::ByRepository => Self::ByRepository,
        }
    }
}

impl From<AttentionCategoryDto> for AttentionCategory {
    fn from(value: AttentionCategoryDto) -> Self {
        match value {
            AttentionCategoryDto::Respond => Self::Respond,
            AttentionCategoryDto::Review => Self::Review,
            AttentionCategoryDto::Approved => Self::Approved,
            AttentionCategoryDto::ReviewFollowUp => Self::ReviewFollowUp,
            AttentionCategoryDto::TeamRequest => Self::TeamRequest,
        }
    }
}

impl From<ModifierDto> for Modifier {
    fn from(value: ModifierDto) -> Self {
        match value {
            ModifierDto::Control => Self::Control,
            ModifierDto::Alt => Self::Alt,
            ModifierDto::Shift => Self::Shift,
            ModifierDto::Meta => Self::Meta,
        }
    }
}

impl From<PatternKindDto> for PatternKind {
    fn from(value: PatternKindDto) -> Self {
        match value {
            PatternKindDto::FillInTemplate => Self::FillInTemplate,
        }
    }
}

impl TryFrom<RepositoryNameDto> for RepositoryName {
    type Error = ValueError;
    fn try_from(value: RepositoryNameDto) -> Result<Self, Self::Error> {
        Self::new(value.owner, value.name).map_err(ValueError::from)
    }
}

impl TryFrom<SectionKeyDto> for SectionKey {
    type Error = ValueError;
    fn try_from(value: SectionKeyDto) -> Result<Self, Self::Error> {
        Ok(match value {
            SectionKeyDto::Category { category } => Self::Category(category.into()),
            SectionKeyDto::Repository { repository } => Self::Repository(repository.try_into()?),
        })
    }
}

impl TryFrom<CollapseKeyDto> for CollapseKey {
    type Error = ValueError;
    fn try_from(value: CollapseKeyDto) -> Result<Self, Self::Error> {
        Ok(match value {
            CollapseKeyDto::Section { section } => Self::Section(section.try_into()?),
            CollapseKeyDto::Group { section, group } => {
                Self::Group(section.try_into()?, GroupKey::new(group)?)
            }
        })
    }
}

impl LanguagePreferenceDto {
    pub fn resolve(self, shipped: &ShippedLocales) -> Result<LanguagePreference, ValueError> {
        Ok(match self {
            Self::MatchSystem => LanguagePreference::MatchSystem,
            Self::Explicit { locale } => {
                LanguagePreference::Explicit(Locale::new(&locale, shipped)?)
            }
        })
    }
}

impl TryFrom<ShortcutDto> for Shortcut {
    type Error = ShortcutErrorDto;
    fn try_from(value: ShortcutDto) -> Result<Self, Self::Error> {
        Self::new(
            value.modifiers.into_iter().map(Into::into).collect(),
            value.key,
        )
        .map_err(|_| ShortcutErrorDto::Unsupported)
    }
}

impl From<PatternRuleDto> for PatternRule {
    fn from(value: PatternRuleDto) -> Self {
        Self::new(value.kind.into(), value.source, value.enabled)
    }
}
