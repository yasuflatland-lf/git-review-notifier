use crate::ipc::dto::{
    CollapseKeyDto, DarkAppearanceDto, FadingDto, KeyPressDto, LanguagePreferenceDto,
    PatternRuleDto, RepositoryNameDto, SectionKeyDto, ShortcutErrorDto,
};
use pr_nudger_domain::{
    appearance::{AppearanceLevel, DarkAppearance},
    error::ValueError,
    fading::{FadeDays, Fading},
    grouping::{GroupKey, PatternRule},
    identity::RepositoryName,
    language::{LanguagePreference, Locale, ShippedLocales},
    section::SectionKey,
    settings::{CollapseKey, Shortcut},
};

impl TryFrom<DarkAppearanceDto> for DarkAppearance {
    type Error = ValueError;

    fn try_from(value: DarkAppearanceDto) -> Result<Self, Self::Error> {
        Ok(Self::new(
            AppearanceLevel::new(value.background)?,
            AppearanceLevel::new(value.text)?,
        ))
    }
}

impl TryFrom<FadingDto> for Fading {
    type Error = ValueError;

    fn try_from(value: FadingDto) -> Result<Self, Self::Error> {
        Ok(Self::new(value.on, FadeDays::new(value.days)?))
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

impl TryFrom<KeyPressDto> for Shortcut {
    type Error = ShortcutErrorDto;
    fn try_from(value: KeyPressDto) -> Result<Self, Self::Error> {
        Self::record(
            value.modifiers.into_iter().map(Into::into).collect(),
            &value.code,
        )
        .map_err(|_| ShortcutErrorDto::Unsupported)
    }
}

impl From<PatternRuleDto> for PatternRule {
    fn from(value: PatternRuleDto) -> Self {
        Self::new(value.kind.into(), value.source, value.enabled)
    }
}
