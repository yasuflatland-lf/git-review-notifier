use crate::{
    access_token::delete_credentials,
    credentials::{
        Credentials, DeviceLogin, LoginMethod, LoginPoll, SecretToken, TokenOwner, TokenScope,
    },
    errors::StoreError,
    ports::{CheckTokenError, PollLoginError, Ports, StartLoginError},
    session::{LoginCode, LoginFailure, LoginState, PendingLogin, Session},
    settings,
};
use grn_domain::{
    identity::{Account, Host},
    search::SearchQuery,
    settings::{AccessScope, Settings},
};
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoginStep {
    PollAgainAfter(Duration),
    Finished,
}

/// The host a login talks to: the account's host, or github.com while logged out.
pub fn login_host(session: &Session) -> Host {
    session
        .account
        .as_ref()
        .map(|account| account.host().clone())
        .unwrap_or_else(|| Host::new("github.com").expect("github.com is supported"))
}

pub async fn request_code(
    ports: &Ports,
    host: &Host,
    scope: AccessScope,
) -> Result<DeviceLogin, StartLoginError> {
    ports.authentication.start_device_login(host, scope).await
}

pub async fn show_code(
    ports: &Ports,
    session: &mut Session,
    scope: AccessScope,
    code: Result<DeviceLogin, StartLoginError>,
) -> LoginStep {
    match code {
        Ok(code) => {
            let interval = code.interval;
            session.login = LoginState::ShowingCode(LoginCode::from(&code));
            session.pending_login = Some(PendingLogin { code, scope });
            crate::build_display::publish(ports, session).await;
            LoginStep::PollAgainAfter(interval)
        }
        Err(error) => fail_login(ports, session, error.into()).await,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PollRequest {
    host: Host,
    code: DeviceLogin,
    scope: AccessScope,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PollResponse {
    /// The code expired, so a new one was requested.
    NewCode(Result<DeviceLogin, StartLoginError>),
    Waiting,
    SlowDown,
    Granted {
        credentials: Credentials,
        owner: Result<TokenOwner, CheckTokenError>,
    },
    Failed(LoginFailure),
}

pub fn begin_poll(session: &Session) -> Option<PollRequest> {
    let pending = session.pending_login.as_ref()?;
    Some(PollRequest {
        host: login_host(session),
        code: pending.code.clone(),
        scope: pending.scope,
    })
}

pub async fn poll(ports: &Ports, request: &PollRequest) -> PollResponse {
    let result = if ports.clock.now() >= request.code.expires_at {
        Err(PollLoginError::Expired)
    } else {
        ports.authentication.poll_device_login(&request.code).await
    };
    match result {
        Err(PollLoginError::Expired) => {
            PollResponse::NewCode(request_code(ports, &request.host, request.scope).await)
        }
        Ok(LoginPoll::Pending) | Err(PollLoginError::Offline | PollLoginError::Unavailable) => {
            PollResponse::Waiting
        }
        Ok(LoginPoll::SlowDown) => PollResponse::SlowDown,
        Ok(LoginPoll::Granted(credentials)) => {
            let owner = ports
                .authentication
                .check_token(&request.host, &credentials.access_token)
                .await;
            PollResponse::Granted { credentials, owner }
        }
        Err(PollLoginError::Denied) => PollResponse::Failed(LoginFailure::Denied),
        Err(PollLoginError::NotConfigured) => PollResponse::Failed(LoginFailure::NotConfigured),
    }
}

pub async fn finish_poll(
    ports: &Ports,
    session: &mut Session,
    request: &PollRequest,
    response: PollResponse,
) -> LoginStep {
    let Some(pending) = &mut session.pending_login else {
        return LoginStep::Finished;
    };
    if pending.code.device_code != request.code.device_code {
        return LoginStep::Finished;
    }
    match response {
        PollResponse::NewCode(code) => show_code(ports, session, request.scope, code).await,
        PollResponse::Waiting => LoginStep::PollAgainAfter(pending.code.interval),
        PollResponse::SlowDown => {
            pending.code.interval += Duration::from_secs(5);
            LoginStep::PollAgainAfter(pending.code.interval)
        }
        PollResponse::Granted { credentials, owner } => {
            let owner = match owner {
                Ok(owner) => owner,
                Err(error) => return fail_login(ports, session, error.into()).await,
            };
            match complete_login(ports, session, request.host.clone(), credentials, owner).await {
                Ok(()) => LoginStep::Finished,
                Err(error) => fail_login(ports, session, error).await,
            }
        }
        PollResponse::Failed(failure) => fail_login(ports, session, failure).await,
    }
}

async fn fail_login(ports: &Ports, session: &mut Session, failure: LoginFailure) -> LoginStep {
    session.login = LoginState::Failed(failure);
    session.pending_login = None;
    crate::build_display::publish(ports, session).await;
    LoginStep::Finished
}

pub async fn cancel_login(ports: &Ports, session: &mut Session) {
    session.login = LoginState::Idle;
    session.pending_login = None;
    crate::build_display::publish(ports, session).await;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TokenCheck {
    host: Host,
    credentials: Credentials,
}

pub fn begin_token_login(session: &Session, token: SecretToken) -> TokenCheck {
    TokenCheck {
        host: login_host(session),
        credentials: Credentials {
            access_token: token,
            refresh_token: None,
            expires_at: None,
            scope: session.scope,
            method: LoginMethod::PastedToken,
        },
    }
}

pub async fn check_token(ports: &Ports, check: &TokenCheck) -> Result<TokenOwner, CheckTokenError> {
    ports
        .authentication
        .check_token(&check.host, &check.credentials.access_token)
        .await
}

pub async fn finish_token_login(
    ports: &Ports,
    session: &mut Session,
    check: TokenCheck,
    owner: Result<TokenOwner, CheckTokenError>,
) -> Result<(), LoginFailure> {
    complete_login(ports, session, check.host, check.credentials, owner?).await
}

async fn complete_login(
    ports: &Ports,
    session: &mut Session,
    host: Host,
    mut credentials: Credentials,
    owner: TokenOwner,
) -> Result<(), LoginFailure> {
    credentials.scope = match owner.scope {
        TokenScope::Granted(scope) => scope,
        TokenScope::Missing(scope) => return Err(LoginFailure::MissingScope(scope)),
    };
    let account = Account::new(host, owner.login);
    let store = &ports.settings_store;
    let saved_settings = store
        .load(&account)
        .await
        .map_err(store_failure("load settings"))?;
    let needs_defaults = saved_settings.is_none();
    let settings = saved_settings.unwrap_or_else(|| Settings::default_for(account.clone()));
    ports
        .credential_store
        .save(&account, &credentials)
        .await
        .map_err(store_failure("save credentials"))?;
    let account_changed = session.account.as_ref() != Some(&account);
    if account_changed && let Err(error) = store.save_current_account(Some(&account)).await {
        if let Err(error) = delete_credentials(ports, &account).await {
            eprintln!("delete new credentials: {error}");
        }
        return Err(store_failure("save current account")(error));
    }

    if needs_defaults && let Err(error) = store.save(&settings).await {
        eprintln!("save default settings: {error}");
    }

    if account_changed {
        if let Some(previous) = &session.account {
            if let Err(error) = delete_credentials(ports, previous).await {
                eprintln!("warning: could not delete previous credentials: {error}");
            }
            if let Err(error) = ports.snapshot_store.delete(previous).await {
                eprintln!("delete previous snapshot: {error}");
            }
        }
        session.tracked = None;
        session.truncated = false;
        session.query = SearchQuery::parse("");
        session.sync = Default::default();
    }
    session.account = Some(account);
    session.avatar_url = Some(owner.avatar_url);
    session.scope = credentials.scope;
    session.settings = Some(settings);
    session.login = LoginState::Done;
    session.pending_login = None;
    session.sync.failure = None;
    crate::build_display::publish(ports, session).await;
    if let Some(settings) = &session.settings {
        settings::apply_to_system(ports, settings).await;
    }
    settings::publish(ports, session).await;
    Ok(())
}

fn store_failure(step: &'static str) -> impl FnOnce(StoreError) -> LoginFailure {
    move |error| {
        eprintln!("{step}: {error}");
        LoginFailure::Unavailable
    }
}

impl From<StartLoginError> for LoginFailure {
    fn from(error: StartLoginError) -> Self {
        match error {
            StartLoginError::NotConfigured => Self::NotConfigured,
            StartLoginError::Offline => Self::Offline,
            StartLoginError::Unavailable => Self::Unavailable,
        }
    }
}

impl From<CheckTokenError> for LoginFailure {
    fn from(error: CheckTokenError) -> Self {
        match error {
            CheckTokenError::Revoked => Self::Denied,
            CheckTokenError::Offline => Self::Offline,
            CheckTokenError::Unavailable => Self::Unavailable,
        }
    }
}

#[cfg(test)]
mod tests;
