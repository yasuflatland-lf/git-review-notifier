use crate::credentials::DeviceLogin;
use grn_domain::{
    identity::Account,
    language::ShippedLocales,
    open_target::OpenTarget,
    pull_request::Snapshot,
    search::SearchQuery,
    settings::{AccessScope, Settings},
    time::Timestamp,
    tracking::TrackedPullRequests,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub account: Option<Account>,
    /// The current account's avatar URL, if known from a token check.
    pub avatar_url: Option<String>,
    /// The permission granted at login or read from credentials during restore or sync.
    pub scope: AccessScope,
    /// Present when there is an account because settings belong to that account.
    pub settings: Option<Settings>,
    pub tracked: Option<TrackedPullRequests>,
    /// The composition root sets this from the message catalogs.
    pub shipped_locales: ShippedLocales,
    pub query: SearchQuery,
    pub sync: SyncStatus,
    pub login: LoginState,
    /// Never copied into `PanelState`.
    pub pending_login: Option<PendingLogin>,
    pub truncated: bool,
}

impl Session {
    /// The snapshot of the last successful sync, if any.
    pub fn snapshot(&self) -> Option<&Snapshot> {
        self.tracked
            .as_ref()
            .and_then(TrackedPullRequests::snapshot)
    }
}

impl Default for Session {
    fn default() -> Self {
        Self {
            account: None,
            avatar_url: None,
            scope: AccessScope::PrivateIncluded,
            settings: None,
            tracked: None,
            shipped_locales: ShippedLocales::new(vec!["en".into()]).expect("English is shipped"),
            query: SearchQuery::empty(),
            sync: SyncStatus::default(),
            login: LoginState::default(),
            pending_login: None,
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
    ShowingCode(LoginCode),
    Failed(LoginFailure),
    Done,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoginCode {
    pub user_code: String,
    pub verification: OpenTarget,
    pub expires_at: Timestamp,
}

impl From<&DeviceLogin> for LoginCode {
    fn from(login: &DeviceLogin) -> Self {
        Self {
            user_code: login.user_code.clone(),
            verification: login.verification.clone(),
            expires_at: login.expires_at,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingLogin {
    /// The device login to poll.
    pub code: DeviceLogin,
    /// The requested access scope.
    pub scope: AccessScope,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoginFailure {
    Denied,
    MissingScope(AccessScope),
    NotConfigured,
    Offline,
    Unavailable,
}

#[cfg(test)]
mod tests {
    use super::Session;

    #[test]
    fn snapshot_is_none_before_the_first_sync() {
        assert!(Session::default().snapshot().is_none());
    }
}
