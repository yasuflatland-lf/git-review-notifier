use crate::ipc::dto::{
    AccountDto, LoginFailureDto, LoginStateDto, PanelAccessDto, PanelStateDto, PermissionChoiceDto,
    SyncFailureDto, SyncPhaseDto, SyncStatusDto, UpdateDto,
};
use grn_application::{
    credentials::PermissionChoice,
    session::{LoginFailure, LoginState, SyncFailure, SyncPhase, SyncStatus},
    view_state::{PanelAccess, PanelState},
};
use grn_domain::{identity::Account, update::release_page};

impl From<&SyncPhase> for SyncPhaseDto {
    fn from(value: &SyncPhase) -> Self {
        match value {
            SyncPhase::Idle => Self::Idle,
            SyncPhase::FirstSync => Self::FirstSync,
            SyncPhase::Syncing => Self::Syncing,
        }
    }
}

impl From<&PanelState> for PanelStateDto {
    fn from(value: &PanelState) -> Self {
        Self {
            locale: value.locale.tag().into(),
            access: (&value.access).into(),
            account: value.account.as_ref().map(Into::into),
            avatar_url: value.avatar_url.clone(),
            query: value.query.words().join(" "),
            badge: value.badge.count(),
            tree: (&value.tree).into(),
            sync: (&value.sync).into(),
            truncated: value.truncated,
            update: value.update.as_ref().map(|version| UpdateDto {
                version: version.to_string(),
                url: release_page(version).as_str().into(),
            }),
        }
    }
}

impl From<&PermissionChoice> for PermissionChoiceDto {
    fn from(value: &PermissionChoice) -> Self {
        Self {
            scope: (&value.scope).into(),
            scope_name: value.details.name.clone(),
            token_url: value.details.token_page.as_str().into(),
        }
    }
}

impl From<&Account> for AccountDto {
    fn from(value: &Account) -> Self {
        Self {
            host: value.host().as_str().into(),
            login: value.login().as_str().into(),
        }
    }
}

impl From<&SyncStatus> for SyncStatusDto {
    fn from(value: &SyncStatus) -> Self {
        Self {
            phase: (&value.phase).into(),
            failure: value.failure.as_ref().map(Into::into),
            last_success: value.last_success.map(|time| time.millis()),
        }
    }
}

impl From<&PanelAccess> for PanelAccessDto {
    fn from(value: &PanelAccess) -> Self {
        match value {
            PanelAccess::LoggedIn => Self::LoggedIn,
            PanelAccess::Login(state) => Self::Login {
                state: state.into(),
            },
        }
    }
}

impl From<&LoginState> for LoginStateDto {
    fn from(value: &LoginState) -> Self {
        match value {
            LoginState::Idle => Self::Idle,
            LoginState::ShowingCode(code) => Self::ShowingCode {
                user_code: code.user_code.clone(),
                verification_url: code.verification.as_str().into(),
                expires_at: code.expires_at.millis(),
            },
            LoginState::Failed(failure) => Self::Failed {
                failure: failure.into(),
            },
            LoginState::Done(_) => Self::Done,
        }
    }
}

impl From<&LoginFailure> for LoginFailureDto {
    fn from(value: &LoginFailure) -> Self {
        match value {
            LoginFailure::Denied => Self::Denied,
            LoginFailure::MissingScope(scope) => Self::MissingScope {
                scope: scope.into(),
            },
            LoginFailure::NotConfigured => Self::NotConfigured,
            LoginFailure::Offline => Self::Offline,
            LoginFailure::Unavailable => Self::Unavailable,
        }
    }
}

impl From<&SyncFailure> for SyncFailureDto {
    fn from(value: &SyncFailure) -> Self {
        match value {
            SyncFailure::Offline => Self::Offline,
            SyncFailure::LoginExpired => Self::LoginExpired,
            SyncFailure::LoginRevoked => Self::LoginRevoked,
            SyncFailure::RateLimited(reset) => Self::RateLimited {
                reset: reset.millis(),
            },
            SyncFailure::GitHubFailing => Self::GitHubFailing,
        }
    }
}
