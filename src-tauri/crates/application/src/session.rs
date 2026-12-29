use crate::credentials::DeviceLogin;
use grn_domain::{
    identity::Account,
    language::ShippedLocales,
    search::SearchQuery,
    settings::{AccessScope, Settings},
    time::Timestamp,
    tracking::TrackedPullRequests,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub shipped_locales: ShippedLocales,
    pub account: Option<Account>,
    /// The current account's avatar URL, if known from a token check.
    pub avatar_url: Option<String>,
    pub scope: AccessScope,
    /// Present when there is an account because settings belong to that account.
    pub settings: Option<Settings>,
    pub tracked: Option<TrackedPullRequests>,
    pub query: SearchQuery,
    pub sync: SyncStatus,
    pub login: LoginState,
    pub truncated: bool,
}

impl Default for Session {
    fn default() -> Self {
        Self {
            shipped_locales: ShippedLocales::new(vec!["en".into()])
                .expect("English is always shipped"),
            account: None,
            avatar_url: None,
            scope: AccessScope::PrivateIncluded,
            settings: None,
            tracked: None,
            query: SearchQuery::parse(""),
            sync: SyncStatus::default(),
            login: LoginState::default(),
            truncated: false,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SyncStatus {
    pub phase: SyncPhase,
    pub failure: Option<SyncFailure>,
    pub last_success: Option<Timestamp>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum SyncPhase {
    #[default]
    Idle,
    FirstSync,
    Syncing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SyncFailure {
    Offline,
    LoginExpired,
    LoginRevoked,
    RateLimited(Timestamp),
    GitHubFailing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SyncOutcome {
    Succeeded,
    Failed(SyncFailure),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum LoginState {
    #[default]
    Idle,
    ShowingCode(DeviceLogin),
    Failed(LoginFailure),
    Done,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoginFailure {
    Denied,
    MissingScope(AccessScope),
    NotConfigured,
    Offline,
    Unavailable,
}
