use crate::{
    display::SectionKey,
    error::ValueError,
    grouping::{GroupKey, PatternList, PatternRule},
    identity::{Account, Actor, ActorKind, Host, Login, PullRequestRef, RepositoryName},
    language::LanguagePreference,
    pull_request::Snapshot,
};
use std::collections::{BTreeMap, BTreeSet};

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
    pub fn new(modifiers: Vec<Modifier>, key: String) -> Result<Self, ValueError> {
        if modifiers.is_empty() {
            return Err(ValueError::MissingModifier);
        }
        if key.trim().is_empty() {
            return Err(ValueError::MissingKey);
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
pub struct MutedRepositories {
    repositories: BTreeSet<(Host, RepositoryName)>,
}

impl MutedRepositories {
    pub fn new(entries: Vec<(Host, RepositoryName)>) -> Result<Self, ValueError> {
        let mut repositories = BTreeSet::new();
        for entry in entries {
            if !repositories.insert(entry) {
                return Err(ValueError::DuplicateRepository);
            }
        }
        Ok(Self { repositories })
    }

    pub fn contains(&self, reference: &PullRequestRef) -> bool {
        self.repositories
            .contains(&(reference.host().clone(), reference.repository().clone()))
    }

    pub fn repositories(&self) -> &BTreeSet<(Host, RepositoryName)> {
        &self.repositories
    }
}

#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub struct CollapseState {
    keys: BTreeSet<CollapseKey>,
}

impl CollapseState {
    pub fn new(entries: Vec<CollapseKey>) -> Result<Self, ValueError> {
        let mut keys = BTreeSet::new();
        for entry in entries {
            if !keys.insert(entry) {
                return Err(ValueError::DuplicateCollapseKey);
            }
        }
        Ok(Self { keys })
    }

    pub fn keys(&self) -> &BTreeSet<CollapseKey> {
        &self.keys
    }
}

#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub struct KnownBots {
    bots: BTreeMap<Login, bool>,
}

impl KnownBots {
    pub fn new(entries: Vec<(Login, bool)>) -> Result<Self, ValueError> {
        let mut bots = BTreeMap::new();
        for (login, treated_as_human) in entries {
            if bots.insert(login, treated_as_human).is_some() {
                return Err(ValueError::DuplicateBot);
            }
        }
        Ok(Self { bots })
    }

    /// True for a human, and for a bot the viewer treats like a human.
    pub fn treats_as_human(&self, actor: &Actor) -> bool {
        actor.kind() == ActorKind::Human || self.bots.get(actor.login()) == Some(&true)
    }

    pub fn bots(&self) -> &BTreeMap<Login, bool> {
        &self.bots
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    account: Account,
    patterns: Vec<PatternRule>,
    muted_repositories: MutedRepositories,
    known_bots: KnownBots,
    language: LanguagePreference,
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
            view: View::ForYou,
            collapse_state: CollapseState::default(),
            launch_at_login: true,
            shortcut: None,
        }
    }

    pub fn set_patterns(&mut self, patterns: PatternList) {
        self.patterns = patterns.into_rules();
    }

    pub fn add_pattern(&mut self, rule: PatternRule) {
        self.patterns.push(rule);
    }

    pub fn mute(&mut self, host: Host, repository: RepositoryName) {
        self.muted_repositories
            .repositories
            .insert((host, repository));
    }

    pub fn unmute(&mut self, host: Host, repository: RepositoryName) {
        self.muted_repositories
            .repositories
            .remove(&(host, repository));
    }

    /// Records every bot among the snapshot's actors. Returns whether a login was added.
    pub fn record_bots(&mut self, snapshot: &Snapshot) -> bool {
        let before = self.known_bots.bots.len();
        for pr in snapshot.pull_requests().values() {
            for actor in pr.actors().filter(|actor| actor.kind() == ActorKind::Bot) {
                self.record_bot(actor.login().clone());
            }
        }
        self.known_bots.bots.len() > before
    }

    pub fn record_bot(&mut self, login: Login) {
        self.known_bots.bots.entry(login).or_insert(false);
    }

    pub fn set_bot_treatment(&mut self, login: &Login, treat_as_human: bool) -> Option<()> {
        *self.known_bots.bots.get_mut(login)? = treat_as_human;
        Some(())
    }

    pub fn set_collapsed(&mut self, key: CollapseKey, collapsed: bool) {
        if collapsed {
            self.collapse_state.keys.insert(key);
        } else {
            self.collapse_state.keys.remove(&key);
        }
    }

    pub fn set_language(&mut self, language: LanguagePreference) {
        self.language = language;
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

    pub fn clear_shortcut(&mut self) {
        self.shortcut = None;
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
