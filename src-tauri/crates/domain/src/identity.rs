use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum IdentityError {
    #[error("empty host")]
    EmptyHost,
    #[error("unsupported GitHub host")]
    UnsupportedHost,
    #[error("empty login")]
    EmptyLogin,
    #[error("empty repository owner")]
    EmptyOwner,
    #[error("empty repository name")]
    EmptyRepositoryName,
    #[error("pull request number must be positive")]
    ZeroPullRequestNumber,
    #[error("duplicate bot login")]
    DuplicateBot,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Host(String);

impl Host {
    pub fn new(value: &str) -> Result<Self, IdentityError> {
        match value {
            "" => Err(IdentityError::EmptyHost),
            "github.com" => Ok(Self(value.into())),
            _ => Err(IdentityError::UnsupportedHost),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Login(String);

impl Login {
    pub fn new(value: &str) -> Result<Self, IdentityError> {
        if value.is_empty() {
            return Err(IdentityError::EmptyLogin);
        }
        Ok(Self(value.into()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Account {
    host: Host,
    login: Login,
}

impl Account {
    pub fn new(host: Host, login: Login) -> Self {
        Self { host, login }
    }

    pub fn host(&self) -> &Host {
        &self.host
    }

    pub fn login(&self) -> &Login {
        &self.login
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Viewer {
    account: Account,
}

impl Viewer {
    pub fn new(account: Account) -> Self {
        Self { account }
    }

    pub fn account(&self) -> &Account {
        &self.account
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RepositoryName {
    owner: String,
    name: String,
}

impl RepositoryName {
    pub fn new(owner: String, name: String) -> Result<Self, IdentityError> {
        if owner.is_empty() {
            return Err(IdentityError::EmptyOwner);
        }
        if name.is_empty() {
            return Err(IdentityError::EmptyRepositoryName);
        }
        Ok(Self { owner, name })
    }

    pub fn owner(&self) -> &str {
        &self.owner
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// "owner/name"
    pub fn full_name(&self) -> String {
        format!("{}/{}", self.owner, self.name)
    }

    /// Sort key that ignores case: the lowercased owner, then the lowercased name.
    pub fn alphabetical_key(&self) -> (String, String) {
        (self.owner.to_lowercase(), self.name.to_lowercase())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PullRequestRef {
    host: Host,
    repository: RepositoryName,
    number: u32,
}

impl PullRequestRef {
    pub fn new(host: Host, repository: RepositoryName, number: u32) -> Result<Self, IdentityError> {
        if number == 0 {
            return Err(IdentityError::ZeroPullRequestNumber);
        }
        Ok(Self {
            host,
            repository,
            number,
        })
    }

    pub fn host(&self) -> &Host {
        &self.host
    }

    pub fn repository(&self) -> &RepositoryName {
        &self.repository
    }

    pub fn number(&self) -> u32 {
        self.number
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActorKind {
    Human,
    Bot,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Actor {
    login: Login,
    kind: ActorKind,
    avatar_url: String,
}

impl Actor {
    pub fn new(login: Login, kind: ActorKind, avatar_url: String) -> Self {
        Self {
            login,
            kind,
            avatar_url,
        }
    }

    pub fn login(&self) -> &Login {
        &self.login
    }

    pub fn kind(&self) -> ActorKind {
        self.kind
    }

    pub fn avatar_url(&self) -> &str {
        &self.avatar_url
    }
}

#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub struct KnownBots {
    bots: BTreeMap<Login, bool>,
}

impl KnownBots {
    pub fn new(entries: Vec<(Login, bool)>) -> Result<Self, IdentityError> {
        let mut bots = BTreeMap::new();
        for (login, treated_as_human) in entries {
            if bots.insert(login, treated_as_human).is_some() {
                return Err(IdentityError::DuplicateBot);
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

    /// Adds the login as a bot that is not treated like a human. A login already known keeps its treatment.
    pub fn with_seen(mut self, login: Login) -> Self {
        self.bots.entry(login).or_insert(false);
        self
    }

    /// Returns `None` when the login is not a known bot.
    pub fn with_treatment(mut self, login: &Login, treated_as_human: bool) -> Option<Self> {
        *self.bots.get_mut(login)? = treated_as_human;
        Some(self)
    }
}
