use crate::ipc::dto::{
    AccessScopeDto, KnownBotDto, LanguagePreferenceDto, ModifierDto, PatternKindDto,
    PatternRuleDto, RepositoryEntryDto, SettingsStateDto, ShortcutDto, ViewDto,
};
use grn_application::{list_repositories::RepositoryEntry, view_state::SettingsState};
use grn_domain::{
    grouping::{PatternKind, PatternRule},
    language::LanguagePreference,
    settings::{AccessScope, Modifier, Shortcut, View},
};

impl From<&View> for ViewDto {
    fn from(value: &View) -> Self {
        match value {
            View::ForYou => Self::ForYou,
            View::ByRepository => Self::ByRepository,
        }
    }
}

impl From<&AccessScope> for AccessScopeDto {
    fn from(value: &AccessScope) -> Self {
        match value {
            AccessScope::PrivateIncluded => Self::PrivateIncluded,
            AccessScope::PublicOnly => Self::PublicOnly,
        }
    }
}

impl From<&PatternKind> for PatternKindDto {
    fn from(value: &PatternKind) -> Self {
        match value {
            PatternKind::FillInTemplate => Self::FillInTemplate,
        }
    }
}

impl From<&Modifier> for ModifierDto {
    fn from(value: &Modifier) -> Self {
        match value {
            Modifier::Control => Self::Control,
            Modifier::Alt => Self::Alt,
            Modifier::Shift => Self::Shift,
            Modifier::Meta => Self::Meta,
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
