use crate::{
    access_token::delete_credentials,
    credentials::{Credentials, LoginMethod, LoginPoll, SecretToken, TokenScope},
    errors::StoreError,
    ports::{CheckTokenError, PollLoginError, Ports, StartLoginError},
    session::{LoginCode, LoginFailure, LoginState, PendingLogin, Session},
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

fn host(session: &Session) -> Host {
    session
        .account
        .as_ref()
        .map(|account| account.host().clone())
        .unwrap_or_else(|| Host::new("github.com").expect("github.com is supported"))
}

pub async fn start_login(ports: &Ports, session: &mut Session, scope: AccessScope) {
    request_code(ports, session, scope).await;
}

async fn request_code(ports: &Ports, session: &mut Session, scope: AccessScope) -> LoginStep {
    match ports
        .authentication
        .start_device_login(&host(session), scope)
        .await
    {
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

pub async fn poll_login(ports: &Ports, session: &mut Session) -> LoginStep {
    let Some(pending) = &mut session.pending_login else {
        return LoginStep::Finished;
    };
    let scope = pending.scope;
    let code = &mut pending.code;
    if ports.clock.now() >= code.expires_at {
        return request_code(ports, session, scope).await;
    }
    match ports.authentication.poll_device_login(code).await {
        Ok(LoginPoll::Pending) | Err(PollLoginError::Offline | PollLoginError::Unavailable) => {
            LoginStep::PollAgainAfter(code.interval)
        }
        Ok(LoginPoll::SlowDown) => {
            code.interval += Duration::from_secs(5);
            LoginStep::PollAgainAfter(code.interval)
        }
        Ok(LoginPoll::Granted(credentials)) => {
            match complete_login(ports, session, credentials).await {
                Ok(()) => LoginStep::Finished,
                Err(error) => fail_login(ports, session, error).await,
            }
        }
        Err(PollLoginError::Expired) => request_code(ports, session, scope).await,
        Err(PollLoginError::Denied) => fail_login(ports, session, LoginFailure::Denied).await,
        Err(PollLoginError::NotConfigured) => {
            fail_login(ports, session, LoginFailure::NotConfigured).await
        }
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

pub async fn login_with_token(
    ports: &Ports,
    session: &mut Session,
    token: SecretToken,
) -> Result<(), LoginFailure> {
    let credentials = Credentials {
        access_token: token,
        refresh_token: None,
        expires_at: None,
        scope: session.scope,
        method: LoginMethod::PastedToken,
    };
    complete_login(ports, session, credentials).await
}

async fn complete_login(
    ports: &Ports,
    session: &mut Session,
    mut credentials: Credentials,
) -> Result<(), LoginFailure> {
    let host = host(session);
    let owner = ports
        .authentication
        .check_token(&host, &credentials.access_token)
        .await?;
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
