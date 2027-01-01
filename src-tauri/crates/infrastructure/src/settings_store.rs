use crate::account_file::{self, Invalid, Unreadable};
use async_trait::async_trait;
use pr_nudger_application::{errors::StoreError, ports::SettingsStore};
use pr_nudger_domain::{
    appearance::{AppearanceLevel, DarkAppearance},
    attention::{AttentionCategory, MutedRepositories},
    error::ValueError,
    fading::{FadeDays, Fading},
    grouping::{GroupKey, PatternKind, PatternRule},
    identity::{Account, Host, KnownBots, Login, RepositoryName},
    language::{LanguagePreference, Locale, ShippedLocales},
    section::SectionKey,
    settings::{CollapseKey, CollapseState, Modifier, Settings, SettingsParts, Shortcut, View},
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const VERSION: u64 = 1;

pub struct FileSettingsStore {
    dir: PathBuf,
    shipped: ShippedLocales,
}

impl FileSettingsStore {
    pub fn new(dir: PathBuf, shipped: ShippedLocales) -> Self {
        Self { dir, shipped }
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
            VERSION,
            self.path(settings.account()),
            settings.account(),
            Preferences::from(settings),
        )
        .await
    }
    async fn load(&self, account: &Account) -> Result<Option<Settings>, StoreError> {
        account_file::load(
            VERSION,
            self.path(account),
            Some(account),
            Unreadable::KeepAside,
            |account, file| Preferences::restore(account, file, &self.shipped),
        )
        .await
    }
    async fn save_current_account(&self, account: Option<&Account>) -> Result<(), StoreError> {
        let path = self.current_account_path();
        match account {
            Some(account) => account_file::save(VERSION, path, account, ()).await,
            None => account_file::delete(path).await,
        }
    }
    async fn load_current_account(&self) -> Result<Option<Account>, StoreError> {
        account_file::load(
            VERSION,
            self.current_account_path(),
            None,
            Unreadable::Ignore,
            |account, ()| Ok(account),
        )
        .await
    }
}

pr_nudger_domain::mirror_enum! {
    #[derive(Serialize, Deserialize)]
    enum StoredView mirrors View { ForYou, ByRepository }
}

pr_nudger_domain::mirror_enum! {
    #[derive(Serialize, Deserialize)]
    enum StoredModifier mirrors Modifier { Control, Alt, Shift, Meta }
}

pr_nudger_domain::mirror_enum! {
    #[derive(Serialize, Deserialize)]
    enum Category mirrors AttentionCategory {
        Respond, Review, Approved, ReviewFollowUp, TeamRequest,
    }
}

pr_nudger_domain::mirror_enum! {
    #[derive(Serialize, Deserialize)]
    enum Kind mirrors PatternKind { FillInTemplate }
}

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
        RepositoryName::new(self.owner, self.name).map_err(ValueError::from)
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
struct StoredDarkAppearance {
    background: i64,
    text: i64,
}

impl StoredDarkAppearance {
    fn restore(self) -> DarkAppearance {
        let level = |value| AppearanceLevel::new(u8::try_from(value).ok()?).ok();
        match (level(self.background), level(self.text)) {
            (Some(background), Some(text)) => DarkAppearance::new(background, text),
            _ => {
                tracing::warn!(
                    background = self.background,
                    text = self.text,
                    "Ignoring out-of-range dark appearance levels"
                );
                DarkAppearance::default()
            }
        }
    }
}

#[derive(Serialize, Deserialize)]
struct StoredFading {
    on: bool,
    days: i64,
}

impl StoredFading {
    fn restore(self) -> Fading {
        let days = u16::try_from(self.days)
            .ok()
            .and_then(|days| FadeDays::new(days).ok())
            .unwrap_or_else(|| {
                tracing::warn!(days = self.days, "Ignoring out-of-range fade days");
                Fading::default().days()
            });
        Fading::new(self.on, days)
    }
}

#[derive(Serialize, Deserialize)]
struct Preferences {
    patterns: Vec<Pattern>,
    muted_repositories: Vec<(String, Repository)>,
    known_bots: Vec<(String, bool)>,
    language: Option<String>,
    dark_appearance: Option<StoredDarkAppearance>,
    fading: Option<StoredFading>,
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
            dark_appearance: Some(StoredDarkAppearance {
                background: s.dark_appearance().background().value().into(),
                text: s.dark_appearance().text().value().into(),
            }),
            fading: Some(StoredFading {
                on: s.fading().is_on(),
                days: s.fading().days().value().into(),
            }),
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
    fn restore(
        account: Account,
        file: Self,
        shipped: &ShippedLocales,
    ) -> Result<Settings, Invalid> {
        let patterns = file
            .patterns
            .into_iter()
            .map(|p| PatternRule::new(p.kind.into(), p.text, p.enabled))
            .collect();
        let muted_repositories = MutedRepositories::new(
            file.muted_repositories
                .into_iter()
                .map(|(host, r)| Ok((Host::new(&host)?, r.restore()?)))
                .collect::<Result<_, ValueError>>()?,
        )?;
        let known_bots = KnownBots::new(
            file.known_bots
                .into_iter()
                .map(|(login, human)| Ok((Login::new(&login)?, human)))
                .collect::<Result<_, ValueError>>()?,
        )?;
        let collapse_state = CollapseState::new(
            file.collapse_state
                .into_iter()
                .map(Collapsed::restore)
                .collect::<Result<_, _>>()?,
        )?;
        let language = match file.language {
            None => LanguagePreference::MatchSystem,
            Some(tag) => match Locale::new(&tag, shipped) {
                Ok(locale) => LanguagePreference::Explicit(locale),
                Err(error) => {
                    tracing::warn!(%error, "Ignoring saved language tag {tag:?}");
                    LanguagePreference::MatchSystem
                }
            },
        };
        let shortcut = match file.shortcut {
            Some(shortcut) => Some(Shortcut::new(
                shortcut.modifiers.into_iter().map(Into::into).collect(),
                shortcut.key,
            )?),
            None => None,
        };
        Ok(Settings::restore(SettingsParts {
            account,
            patterns,
            muted_repositories,
            known_bots,
            language,
            dark_appearance: file
                .dark_appearance
                .map(StoredDarkAppearance::restore)
                .unwrap_or_default(),
            fading: file.fading.map(StoredFading::restore).unwrap_or_default(),
            view: file.view.into(),
            collapse_state,
            launch_at_login: file.launch_at_login,
            shortcut,
        }))
    }
}
