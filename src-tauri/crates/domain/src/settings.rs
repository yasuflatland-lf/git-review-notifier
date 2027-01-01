use crate::{
    appearance::DarkAppearance,
    attention::MutedRepositories,
    fading::Fading,
    grouping::{GroupKey, PatternList, PatternRule},
    identity::{Account, ActorKind, Host, KnownBots, Login, RepositoryName},
    language::LanguagePreference,
    pull_request::Snapshot,
    section::SectionKey,
};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SettingsError {
    #[error("shortcut requires a modifier")]
    MissingModifier,
    #[error("shortcut requires a key")]
    MissingKey,
    #[error("duplicate collapse key")]
    DuplicateCollapseKey,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    ForYou,
    ByRepository,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccessScope {
    PrivateIncluded,
    PublicOnly,
}

impl AccessScope {
    /// The choices in the order the login screen lists them. The first is the default.
    pub const CHOICES: [AccessScope; 2] = [Self::PrivateIncluded, Self::PublicOnly];

    /// The choice that is not this one.
    pub fn other(self) -> AccessScope {
        match self {
            Self::PrivateIncluded => Self::PublicOnly,
            Self::PublicOnly => Self::PrivateIncluded,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Modifier {
    Control,
    Alt,
    Shift,
    Meta,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shortcut {
    modifiers: BTreeSet<Modifier>,
    key: String,
}

impl Shortcut {
    /// Builds a shortcut from a key press. `code` is the position of the key as the
    /// UI Events `code` attribute names it, for example `KeyK`, `Digit1`, `Slash`, `F5`.
    /// A leading `Key` or `Digit` is removed, so the stored keys are `K`, `1`, `Slash`, `F5`.
    /// Errors: `SettingsError::MissingModifier` when `modifiers` is empty; `SettingsError::MissingKey`
    /// when `code` is blank or names a modifier key (`Control`, `Alt`, `Shift` or `Meta`,
    /// alone or followed by `Left` or `Right`).
    pub fn record(modifiers: Vec<Modifier>, code: &str) -> Result<Self, SettingsError> {
        let key = code
            .strip_prefix("Key")
            .or_else(|| code.strip_prefix("Digit"))
            .unwrap_or(code);
        let shortcut = Self::new(modifiers, key.into())?;
        let base = code
            .strip_suffix("Left")
            .or_else(|| code.strip_suffix("Right"))
            .unwrap_or(code);
        if matches!(base, "Control" | "Alt" | "Shift" | "Meta") {
            return Err(SettingsError::MissingKey);
        }
        Ok(shortcut)
    }

    /// The key as a US keyboard labels it. The eleven punctuation keys give their character:
    /// Backquote \`, Backslash \\, BracketLeft [, BracketRight ], Comma ",", Equal =, Minus -,
    /// Period ., Quote ', Semicolon ;, Slash /. Every other key gives `key()` unchanged.
    pub fn key_label(&self) -> &str {
        match self.key() {
            "Backquote" => "`",
            "Backslash" => "\\",
            "BracketLeft" => "[",
            "BracketRight" => "]",
            "Comma" => ",",
            "Equal" => "=",
            "Minus" => "-",
            "Period" => ".",
            "Quote" => "'",
            "Semicolon" => ";",
            "Slash" => "/",
            key => key,
        }
    }

    pub fn new(modifiers: Vec<Modifier>, key: String) -> Result<Self, SettingsError> {
        if modifiers.is_empty() {
            return Err(SettingsError::MissingModifier);
        }
        if key.trim().is_empty() {
            return Err(SettingsError::MissingKey);
        }
        Ok(Self {
            modifiers: modifiers.into_iter().collect(),
            key,
        })
    }

    pub fn modifiers(&self) -> &BTreeSet<Modifier> {
        &self.modifiers
    }

    pub fn key(&self) -> &str {
        &self.key
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CollapseKey {
    Section(SectionKey),
    Group(SectionKey, GroupKey),
}

#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub struct CollapseState {
    keys: BTreeSet<CollapseKey>,
}

impl CollapseState {
    pub fn new(entries: Vec<CollapseKey>) -> Result<Self, SettingsError> {
        let mut keys = BTreeSet::new();
        for entry in entries {
            if !keys.insert(entry) {
                return Err(SettingsError::DuplicateCollapseKey);
            }
        }
        Ok(Self { keys })
    }

    pub fn keys(&self) -> &BTreeSet<CollapseKey> {
        &self.keys
    }

    pub fn with(self, key: CollapseKey) -> Self {
        let Self { mut keys } = self;
        keys.insert(key);
        Self { keys }
    }

    pub fn without(self, key: &CollapseKey) -> Self {
        let Self { mut keys } = self;
        keys.remove(key);
        Self { keys }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    account: Account,
    patterns: Vec<PatternRule>,
    muted_repositories: MutedRepositories,
    known_bots: KnownBots,
    language: LanguagePreference,
    dark_appearance: DarkAppearance,
    fading: Fading,
    view: View,
    collapse_state: CollapseState,
    launch_at_login: bool,
    shortcut: Option<Shortcut>,
}

/// Every field of `Settings`. Building it names each field, so a new field cannot be left out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettingsParts {
    pub account: Account,
    pub patterns: Vec<PatternRule>,
    pub muted_repositories: MutedRepositories,
    pub known_bots: KnownBots,
    pub language: LanguagePreference,
    pub dark_appearance: DarkAppearance,
    pub fading: Fading,
    pub view: View,
    pub collapse_state: CollapseState,
    pub launch_at_login: bool,
    pub shortcut: Option<Shortcut>,
}

impl Settings {
    /// Rebuilds saved settings. The parts are value objects and already hold their invariants.
    /// Patterns are taken as saved, enabled or not, parseable or not.
    pub fn restore(parts: SettingsParts) -> Self {
        let SettingsParts {
            account,
            patterns,
            muted_repositories,
            known_bots,
            language,
            dark_appearance,
            fading,
            view,
            collapse_state,
            launch_at_login,
            shortcut,
        } = parts;
        Self {
            account,
            patterns,
            muted_repositories,
            known_bots,
            language,
            dark_appearance,
            fading,
            view,
            collapse_state,
            launch_at_login,
            shortcut,
        }
    }

    pub fn default_for(account: Account) -> Self {
        Self {
            account,
            patterns: Vec::new(),
            muted_repositories: MutedRepositories::default(),
            known_bots: KnownBots::default(),
            language: LanguagePreference::MatchSystem,
            dark_appearance: DarkAppearance::default(),
            fading: Fading::default(),
            view: View::ForYou,
            collapse_state: CollapseState::default(),
            launch_at_login: true,
            shortcut: None,
        }
    }

    pub fn set_patterns(&mut self, patterns: PatternList) {
        self.patterns = patterns.into_rules();
    }

    pub fn mute(&mut self, host: Host, repository: RepositoryName) {
        self.muted_repositories =
            std::mem::take(&mut self.muted_repositories).with(host, repository);
    }

    pub fn unmute(&mut self, host: Host, repository: RepositoryName) {
        self.muted_repositories =
            std::mem::take(&mut self.muted_repositories).without(&host, &repository);
    }

    /// Records every bot among the snapshot's actors. Returns whether a login was added.
    pub fn record_bots(&mut self, snapshot: &Snapshot) -> bool {
        let before = self.known_bots.bots().len();
        for pr in snapshot.pull_requests().values() {
            for actor in pr.actors().filter(|actor| actor.kind() == ActorKind::Bot) {
                self.record_bot(actor.login().clone());
            }
        }
        self.known_bots.bots().len() > before
    }

    pub fn record_bot(&mut self, login: Login) {
        self.known_bots = std::mem::take(&mut self.known_bots).with_seen(login);
    }

    pub fn set_bot_treatment(&mut self, login: &Login, treat_as_human: bool) -> Option<()> {
        self.known_bots = self
            .known_bots
            .clone()
            .with_treatment(login, treat_as_human)?;
        Some(())
    }

    pub fn set_collapsed(&mut self, key: CollapseKey, collapsed: bool) {
        let state = std::mem::take(&mut self.collapse_state);
        self.collapse_state = if collapsed {
            state.with(key)
        } else {
            state.without(&key)
        };
    }

    pub fn set_language(&mut self, language: LanguagePreference) {
        self.language = language;
    }

    pub fn set_dark_appearance(&mut self, appearance: DarkAppearance) {
        self.dark_appearance = appearance;
    }

    pub fn set_fading(&mut self, fading: Fading) {
        self.fading = fading;
    }

    pub fn set_view(&mut self, view: View) {
        self.view = view;
    }

    pub fn set_launch_at_login(&mut self, enabled: bool) {
        self.launch_at_login = enabled;
    }

    pub fn set_shortcut(&mut self, shortcut: Shortcut) {
        self.shortcut = Some(shortcut);
    }

    pub fn account(&self) -> &Account {
        &self.account
    }

    pub fn patterns(&self) -> &[PatternRule] {
        &self.patterns
    }

    pub fn muted_repositories(&self) -> &MutedRepositories {
        &self.muted_repositories
    }

    pub fn known_bots(&self) -> &KnownBots {
        &self.known_bots
    }

    pub fn language(&self) -> &LanguagePreference {
        &self.language
    }

    pub fn dark_appearance(&self) -> DarkAppearance {
        self.dark_appearance
    }

    pub fn fading(&self) -> Fading {
        self.fading
    }

    pub fn view(&self) -> View {
        self.view
    }

    pub fn collapse_state(&self) -> &CollapseState {
        &self.collapse_state
    }

    pub fn launch_at_login(&self) -> bool {
        self.launch_at_login
    }

    pub fn shortcut(&self) -> Option<&Shortcut> {
        self.shortcut.as_ref()
    }
}
