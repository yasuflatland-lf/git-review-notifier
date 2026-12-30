use crate::error::ValueError;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Host(String);

impl Host {
    pub fn new(value: &str) -> Result<Self, ValueError> {
        match value {
            "" => Err(ValueError::EmptyHost),
            "github.com" => Ok(Self(value.into())),
            _ => Err(ValueError::UnsupportedHost),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Login(String);

impl Login {
    pub fn new(value: &str) -> Result<Self, ValueError> {
        if value.is_empty() {
            return Err(ValueError::EmptyLogin);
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
    pub fn new(owner: String, name: String) -> Result<Self, ValueError> {
        if owner.is_empty() {
            return Err(ValueError::EmptyOwner);
        }
        if name.is_empty() {
            return Err(ValueError::EmptyRepositoryName);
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
    pub fn new(host: Host, repository: RepositoryName, number: u32) -> Result<Self, ValueError> {
        if number == 0 {
            return Err(ValueError::ZeroPullRequestNumber);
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
