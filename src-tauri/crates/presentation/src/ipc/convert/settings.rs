use crate::ipc::dto::{
    DarkAppearanceDto, KnownBotDto, LanguagePreferenceDto, PatternRuleDto, RepositoryEntryDto,
    SettingsStateDto, ShortcutDto,
};
use grn_application::{list_repositories::RepositoryEntry, view_state::SettingsState};
use grn_domain::{
    appearance::DarkAppearance, grouping::PatternRule, language::LanguagePreference,
    settings::Shortcut,
};

impl From<DarkAppearance> for DarkAppearanceDto {
    fn from(value: DarkAppearance) -> Self {
        Self {
            background: value.background().value(),
            text: value.text().value(),
        }
    }
}

impl From<&PatternRule> for PatternRuleDto {
    fn from(value: &PatternRule) -> Self {
        Self {
            kind: (&value.kind()).into(),
            source: value.text().into(),
            enabled: value.enabled(),
        }
    }
}

impl From<&Shortcut> for ShortcutDto {
    fn from(value: &Shortcut) -> Self {
        Self {
            modifiers: value.modifiers().iter().map(Into::into).collect(),
            key_label: value.key_label().into(),
        }
    }
}

impl From<&SettingsState> for SettingsStateDto {
    fn from(value: &SettingsState) -> Self {
        let settings = &value.settings;
        Self {
            locale: value.locale.tag().into(),
            account: (&value.account).into(),
            scope: (&value.scope).into(),
            other_scope: (&value.scope.other()).into(),
            patterns: settings.patterns().iter().map(Into::into).collect(),
            known_bots: settings
                .known_bots()
                .bots()
                .iter()
                .map(|(login, trusted)| KnownBotDto {
                    login: login.as_str().into(),
                    trusted: *trusted,
                })
                .collect(),
            dark_appearance: settings.dark_appearance().into(),
            default_dark_appearance: DarkAppearance::default().into(),
            language: settings.language().into(),
            view: (&settings.view()).into(),
            launch_at_login: settings.launch_at_login(),
            shortcut: settings.shortcut().map(Into::into),
        }
    }
}

impl From<&LanguagePreference> for LanguagePreferenceDto {
    fn from(value: &LanguagePreference) -> Self {
        match value {
            LanguagePreference::MatchSystem => Self::MatchSystem,
            LanguagePreference::Explicit(locale) => Self::Explicit {
                locale: locale.tag().into(),
            },
        }
    }
}

impl From<RepositoryEntry> for RepositoryEntryDto {
    fn from(value: RepositoryEntry) -> Self {
        Self {
            repository: (&value.repository).into(),
            name: (&value.name).into(),
            open_pull_requests: value.open_pull_requests,
            muted: value.muted,
        }
    }
}
