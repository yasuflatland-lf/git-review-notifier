use crate::credentials::DeviceLogin;
use grn_domain::{
    identity::{Account, Host},
    language::ShippedLocales,
    open_target::OpenTarget,
    pull_request::Snapshot,
    search::SearchQuery,
    settings::{AccessScope, Settings},
    time::Timestamp,
    tracking::TrackedPullRequests,
    update::{self, AppVersion, UpdateState},
};
use std::time::Duration;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    running_version: Option<AppVersion>,
    update: UpdateState,
    shipped_locales: ShippedLocales,
    login: LoginFlow,
    // A panel close can still be waiting when the viewer logs out and back in.
    completed_logins: u64,
    signed_in: Option<SignedIn>,
}

/// Everything that belongs to the logged-in account.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignedIn {
    settings: Settings,
    tracked: TrackedPullRequests,
    scope: AccessScope,
    avatar_url: Option<String>,
    query: SearchQuery,
    sync: SyncStatus,
    truncated: bool,
}

/// The login in progress. `LoginState` is the view of it that the panel receives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoginFlow {
    Idle,
    ShowingCode(PendingLogin),
    Failed(LoginFailure),
    Done,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingLogin {
    code: DeviceLogin,
    scope: AccessScope,
}

impl Session {
    /// Logged out, no login in progress.
    pub fn new(shipped_locales: ShippedLocales) -> Self {
        Self {
            shipped_locales,
            login: LoginFlow::Idle,
            completed_logins: 0,
            running_version: None,
            update: UpdateState::default(),
            signed_in: None,
        }
    }

    /// Logged in from saved data at startup.
    pub fn restored(shipped_locales: ShippedLocales, signed_in: SignedIn) -> Self {
        Self {
            signed_in: Some(signed_in),
            ..Self::new(shipped_locales)
        }
    }

    pub fn running_version(&self) -> Option<&AppVersion> {
        self.running_version.as_ref()
    }

    pub fn set_running_version(&mut self, version: Option<AppVersion>) {
        self.running_version = version;
    }

    pub fn update(&self) -> &UpdateState {
        &self.update
    }

    pub fn set_update(&mut self, state: UpdateState) {
        self.update = state;
    }

    pub fn available_update(&self) -> Option<&AppVersion> {
        update::available(self.running_version()?, self.update())
    }

    pub fn shipped_locales(&self) -> &ShippedLocales {
        &self.shipped_locales
    }

    pub fn signed_in(&self) -> Option<&SignedIn> {
        self.signed_in.as_ref()
    }

    pub fn signed_in_mut(&mut self) -> Option<&mut SignedIn> {
        self.signed_in.as_mut()
    }

    /// The snapshot of the last successful sync, if any. Unchanged for callers.
    pub fn snapshot(&self) -> Option<&Snapshot> {
        self.signed_in()?.tracked().snapshot()
    }

    /// The account's host, or github.com while logged out.
    pub fn host(&self) -> Host {
        self.signed_in()
            .map(|s| s.account().host().clone())
            .unwrap_or_else(|| Host::new("github.com").expect("github.com is supported"))
    }

    pub fn login_state(&self) -> LoginState {
        match &self.login {
            LoginFlow::Idle => LoginState::Idle,
            LoginFlow::ShowingCode(pending) => {
                LoginState::ShowingCode(LoginCode::from(pending.code()))
            }
            LoginFlow::Failed(failure) => LoginState::Failed(failure.clone()),
            LoginFlow::Done => LoginState::Done(self.completed_logins),
        }
    }

    pub fn pending_login(&self) -> Option<&PendingLogin> {
        match &self.login {
            LoginFlow::ShowingCode(pending) => Some(pending),
            _ => None,
        }
    }

    pub fn pending_login_mut(&mut self) -> Option<&mut PendingLogin> {
        match &mut self.login {
            LoginFlow::ShowingCode(pending) => Some(pending),
            _ => None,
        }
    }

    pub fn show_code(&mut self, code: DeviceLogin, scope: AccessScope) {
        self.login = LoginFlow::ShowingCode(PendingLogin { code, scope });
    }

    pub fn fail_login(&mut self, failure: LoginFailure) {
        self.login = LoginFlow::Failed(failure);
    }

    pub fn cancel_login(&mut self) {
        if !matches!(self.login, LoginFlow::Done) {
            self.reset_login();
        }
    }

    pub(crate) fn reset_login(&mut self) {
        self.login = LoginFlow::Idle;
    }

    /// Ends the login as done. When the same account was already logged in, its tracked pull
    /// requests, query, truncated flag and sync status stay and the visible sync failure is cleared.
    /// Otherwise the account starts with no tracked snapshot, an empty query and a default sync status.
    pub fn complete_login(
        &mut self,
        settings: Settings,
        scope: AccessScope,
        avatar_url: Option<String>,
    ) {
        if let Some(current) = self.signed_in_mut()
            && current.account() == settings.account()
        {
            current.settings = settings;
            current.scope = scope;
            current.avatar_url = avatar_url;
            current.sync.failure = None;
        } else {
            self.signed_in = Some(SignedIn::new(settings, None, scope, avatar_url));
        }
        self.completed_logins += 1;
        self.login = LoginFlow::Done;
    }

    /// Logged out, no login in progress. The shipped locales, running version and update state stay.
    pub fn log_out(&mut self) {
        self.signed_in = None;
        self.reset_login();
    }
}

impl SignedIn {
    /// The account is `settings.account()`. Tracked pull requests of another account are dropped
    /// and replaced by an empty value for this account.
    pub fn new(
        settings: Settings,
        tracked: Option<TrackedPullRequests>,
        scope: AccessScope,
        avatar_url: Option<String>,
    ) -> Self {
        let tracked = tracked
            .filter(|t| t.account() == settings.account())
            .unwrap_or_else(|| TrackedPullRequests::new(settings.account().clone()));
        Self {
            settings,
            tracked,
            scope,
            avatar_url,
            query: SearchQuery::empty(),
            sync: SyncStatus::default(),
            truncated: false,
        }
    }

    pub fn account(&self) -> &Account {
        self.settings.account()
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    pub fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }

    pub fn tracked(&self) -> &TrackedPullRequests {
        &self.tracked
    }

    pub fn tracked_mut(&mut self) -> &mut TrackedPullRequests {
        &mut self.tracked
    }

    pub fn scope(&self) -> AccessScope {
        self.scope
    }

    pub fn set_scope(&mut self, scope: AccessScope) {
        self.scope = scope;
    }

    pub fn avatar_url(&self) -> Option<&str> {
        self.avatar_url.as_deref()
    }

    pub fn query(&self) -> &SearchQuery {
        &self.query
    }

    pub fn set_query(&mut self, query: SearchQuery) {
        self.query = query;
    }

    pub fn sync(&self) -> &SyncStatus {
        &self.sync
    }

    pub fn sync_mut(&mut self) -> &mut SyncStatus {
        &mut self.sync
    }

    pub fn truncated(&self) -> bool {
        self.truncated
    }

    pub fn set_truncated(&mut self, truncated: bool) {
        self.truncated = truncated;
    }
}

impl PendingLogin {
    pub fn code(&self) -> &DeviceLogin {
        &self.code
    }

    pub fn scope(&self) -> AccessScope {
        self.scope
    }

    /// Lengthens the polling interval.
    pub fn slow_down(&mut self, by: Duration) {
        self.code.interval += by;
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
    Done(u64),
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
pub enum LoginFailure {
    Denied,
    MissingScope(AccessScope),
    NotConfigured,
    Offline,
    Unavailable,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{
        fixtures::{account, device_login},
        with_request,
    };
    use grn_domain::identity::Login;

    fn other_account() -> Account {
        Account::new(account().host().clone(), Login::new("alex").unwrap())
    }

    #[test]
    fn signed_in_drops_tracking_for_another_account() {
        let session = with_request("kai", true);
        let tracked = session.signed_in().unwrap().tracked().clone();
        let signed_in = SignedIn::new(
            Settings::default_for(other_account()),
            Some(tracked),
            AccessScope::PublicOnly,
            None,
        );
        assert_eq!(
            signed_in.tracked(),
            &TrackedPullRequests::new(other_account())
        );
    }

    #[test]
    fn complete_login_keeps_tracking_and_query_only_for_the_same_account() {
        let mut session = with_request("kai", true);
        let current = session.signed_in_mut().unwrap();
        current.set_query(SearchQuery::parse("retry"));
        current.set_truncated(true);
        current.sync_mut().phase = SyncPhase::Syncing;
        current.sync_mut().failure = Some(SyncFailure::Offline);
        let tracked = current.tracked().clone();
        let settings = current.settings().clone();
        session.complete_login(settings, AccessScope::PublicOnly, None);
        let current = session.signed_in().unwrap();
        assert_eq!(current.tracked(), &tracked);
        assert_eq!(current.query(), &SearchQuery::parse("retry"));
        assert!(current.truncated());
        assert_eq!(current.sync().phase, SyncPhase::Syncing);
        assert_eq!(current.sync().failure, None);
        session.complete_login(
            Settings::default_for(other_account()),
            AccessScope::PublicOnly,
            None,
        );
        let current = session.signed_in().unwrap();
        assert_eq!(
            current.tracked(),
            &TrackedPullRequests::new(other_account())
        );
        assert!(current.query().is_empty());
        assert!(!current.truncated());
        assert_eq!(current.sync(), &SyncStatus::default());
    }

    #[test]
    fn log_out_keeps_shipped_locales() {
        let locales = ShippedLocales::new(vec!["en".into(), "ja".into()]).unwrap();
        let mut session = Session::new(locales.clone());
        session.complete_login(
            Settings::default_for(account()),
            AccessScope::PublicOnly,
            None,
        );
        session.log_out();
        assert_eq!(
            session,
            Session {
                completed_logins: 1,
                ..Session::new(locales)
            }
        );
    }

    #[test]
    fn login_state_shows_the_pending_code() {
        let mut session = crate::testing::logged_out();
        let code = device_login();
        session.show_code(code.clone(), AccessScope::PublicOnly);
        assert_eq!(session.pending_login().unwrap().code(), &code);
        assert_eq!(
            session.login_state(),
            LoginState::ShowingCode(LoginCode::from(&code))
        );
    }

    #[test]
    fn snapshot_is_none_before_the_first_sync() {
        assert!(crate::testing::logged_out().snapshot().is_none());
    }
}
