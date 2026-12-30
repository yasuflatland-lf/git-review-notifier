use crate::account_file::{self, Invalid, Unreadable};
use async_trait::async_trait;
use grn_application::{errors::StoreError, ports::SettingsStore};
use grn_domain::{
    attention::AttentionCategory,
    display::SectionKey,
    error::ValueError,
    grouping::{GroupKey, PatternKind, PatternRule},
    identity::{Account, Host, Login, RepositoryName},
    language::{LanguagePreference, Locale, ShippedLocales},
    settings::{
        CollapseKey, CollapseState, KnownBots, Modifier, MutedRepositories, Settings, Shortcut,
        View,
    },
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub struct FileSettingsStore {
    dir: PathBuf,
}

impl FileSettingsStore {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }
    fn path(&self, account: &Account) -> PathBuf {
        account_file::path(&self.dir, "settings", account)
    }
    fn current_account_path(&self) -> PathBuf {
        self.dir.join("current-account.json")
    }
}

#[async_trait]
impl SettingsStore for FileSettingsStore {
    async fn save(&self, settings: &Settings) -> Result<(), StoreError> {
        account_file::save(
            self.path(settings.account()),
            settings.account(),
            Preferences::from(settings),
        )
        .await
    }
    async fn load(&self, account: &Account) -> Result<Option<Settings>, StoreError> {
        account_file::load(
            self.path(account),
            Some(account),
            Unreadable::KeepAside,
            Preferences::restore,
        )
        .await
    }
    async fn save_current_account(&self, account: Option<&Account>) -> Result<(), StoreError> {
        let path = self.current_account_path();
        match account {
            Some(account) => account_file::save(path, account, ()).await,
            None => account_file::delete(path).await,
        }
    }
    async fn load_current_account(&self) -> Result<Option<Account>, StoreError> {
        account_file::load(
            self.current_account_path(),
            None,
            Unreadable::Ignore,
            |account, ()| Ok(account),
        )
        .await
    }
}

stored_enum!(StoredView, View, ForYou, ByRepository);
stored_enum!(StoredModifier, Modifier, Control, Alt, Shift, Meta);
stored_enum!(
    Category,
    AttentionCategory,
    Respond,
    Review,
    Approved,
    TeamRequest
);
stored_enum!(Kind, PatternKind, FillInTemplate);

#[derive(Serialize, Deserialize)]
struct Pattern {
    kind: Kind,
    text: String,
    enabled: bool,
}

#[derive(Serialize, Deserialize)]
struct Repository {
    owner: String,
    name: String,
}

impl From<&RepositoryName> for Repository {
    fn from(r: &RepositoryName) -> Self {
        Self {
            owner: r.owner().into(),
            name: r.name().into(),
        }
    }
}

impl Repository {
    fn restore(self) -> Result<RepositoryName, ValueError> {
        RepositoryName::new(self.owner, self.name)
    }
}

#[derive(Serialize, Deserialize)]
enum Section {
    Category(Category),
    Repository(Repository),
}

impl From<&SectionKey> for Section {
    fn from(key: &SectionKey) -> Self {
        match key {
            SectionKey::Category(c) => Self::Category(c.into()),
            SectionKey::Repository(r) => Self::Repository(r.into()),
        }
    }
}

#[derive(Serialize, Deserialize)]
struct Collapsed {
    section: Section,
    group: Option<String>,
}

impl From<&CollapseKey> for Collapsed {
    fn from(key: &CollapseKey) -> Self {
        let (section, group) = match key {
            CollapseKey::Section(section) => (section, None),
            CollapseKey::Group(section, group) => (section, Some(group.name().into())),
        };
        Self {
            section: section.into(),
            group,
        }
    }
}

impl Collapsed {
    fn restore(self) -> Result<CollapseKey, ValueError> {
        let section = match self.section {
            Section::Category(c) => SectionKey::Category(c.into()),
            Section::Repository(r) => SectionKey::Repository(r.restore()?),
        };
        Ok(match self.group {
            Some(name) => CollapseKey::Group(section, GroupKey::new(name)?),
            None => CollapseKey::Section(section),
        })
    }
}

#[derive(Serialize, Deserialize)]
struct StoredShortcut {
    modifiers: Vec<StoredModifier>,
    key: String,
}

#[derive(Serialize, Deserialize)]
struct Preferences {
    patterns: Vec<Pattern>,
    muted_repositories: Vec<(String, Repository)>,
    known_bots: Vec<(String, bool)>,
    language: Option<String>,
    view: StoredView,
    collapse_state: Vec<Collapsed>,
    launch_at_login: bool,
    shortcut: Option<StoredShortcut>,
}

impl From<&Settings> for Preferences {
    fn from(s: &Settings) -> Self {
        Self {
            patterns: s
                .patterns()
                .iter()
                .map(|p| Pattern {
                    kind: (&p.kind()).into(),
                    text: p.text().into(),
                    enabled: p.enabled(),
                })
                .collect(),
            muted_repositories: s
                .muted_repositories()
                .repositories()
                .iter()
                .map(|(h, r)| (h.as_str().into(), r.into()))
                .collect(),
            known_bots: s
                .known_bots()
                .bots()
                .iter()
                .map(|(l, human)| (l.as_str().into(), *human))
                .collect(),
            language: match s.language() {
                LanguagePreference::MatchSystem => None,
                LanguagePreference::Explicit(locale) => Some(locale.tag().into()),
            },
            view: (&s.view()).into(),
            collapse_state: s.collapse_state().keys().iter().map(Into::into).collect(),
            launch_at_login: s.launch_at_login(),
            shortcut: s.shortcut().map(|s| StoredShortcut {
                modifiers: s.modifiers().iter().map(Into::into).collect(),
                key: s.key().into(),
            }),
        }
    }
}

impl Preferences {
    fn restore(account: Account, file: Self) -> Result<Settings, Invalid> {
        let mut settings = Settings::default_for(account);
        for p in file.patterns {
            settings.add_pattern(PatternRule::new(p.kind.into(), p.text, p.enabled));
        }
        // The aggregate's setters would silently merge duplicate keys.
        let muted = MutedRepositories::new(
            file.muted_repositories
                .into_iter()
                .map(|(host, r)| Ok((Host::new(&host)?, r.restore()?)))
                .collect::<Result<_, ValueError>>()?,
        )?;
        for (host, r) in muted.repositories() {
            settings.mute(host.clone(), r.clone());
        }
        let bots = KnownBots::new(
            file.known_bots
                .into_iter()
                .map(|(login, human)| Ok((Login::new(&login)?, human)))
                .collect::<Result<_, ValueError>>()?,
        )?;
        for (login, human) in bots.bots() {
            settings.record_bot(login.clone());
            settings.set_bot_treatment(login, *human);
        }
        let collapsed = CollapseState::new(
            file.collapse_state
                .into_iter()
                .map(Collapsed::restore)
                .collect::<Result<_, _>>()?,
        )?;
        for key in collapsed.keys() {
            settings.set_collapsed(key.clone(), true);
        }
        settings.set_language(match file.language {
            None => LanguagePreference::MatchSystem,
            Some(tag) => {
                if tag.is_empty() {
                    return Err("empty language tag".into());
                }
                // The store has only the saved tag, so it cannot consult the shipped catalog.
                let shipped = ShippedLocales::new(vec!["en".into(), tag.clone()])?;
                LanguagePreference::Explicit(Locale::new(&tag, &shipped)?)
            }
        });
        settings.set_view(file.view.into());
        settings.set_launch_at_login(file.launch_at_login);
        if let Some(shortcut) = file.shortcut {
            settings.set_shortcut(Shortcut::new(
                shortcut.modifiers.into_iter().map(Into::into).collect(),
                shortcut.key,
            )?);
        }
        Ok(settings)
    }
}
