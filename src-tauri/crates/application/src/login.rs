use crate::{
    credentials::{Credentials, LoginMethod, LoginPoll, SecretToken, TokenScope},
    errors::{AuthError, StoreError},
    ports::Ports,
    publish_panel::publish_panel,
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
    let step = match ports
        .authentication
        .start_device_login(&host(session), scope)
        .await
    {
        Ok(code) => {
            let interval = code.interval;
            session.login = LoginState::ShowingCode(LoginCode::from(&code));
            session.pending_login = Some(PendingLogin { code, scope });
            LoginStep::PollAgainAfter(interval)
        }
        Err(error) => {
            session.pending_login = None;
            session.login = LoginState::Failed(error.into());
            LoginStep::Finished
        }
    };
    publish_panel(ports, session, None).await;
    step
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
    let failure = match ports.authentication.poll_device_login(code).await {
        Ok(LoginPoll::Pending) | Err(AuthError::Offline | AuthError::Unavailable) => {
            return LoginStep::PollAgainAfter(code.interval);
        }
        Ok(LoginPoll::SlowDown) => {
            code.interval += Duration::from_secs(5);
            let interval = code.interval;
            publish_panel(ports, session, None).await;
            return LoginStep::PollAgainAfter(interval);
        }
        Err(AuthError::Expired) => return request_code(ports, session, scope).await,
        Err(error) => error.into(),
        Ok(LoginPoll::Granted(credentials)) => {
            match complete_login(ports, session, credentials).await {
                Ok(()) => return LoginStep::Finished,
                Err(error) => error,
            }
        }
    };
    session.pending_login = None;
    session.login = LoginState::Failed(failure);
    publish_panel(ports, session, None).await;
    LoginStep::Finished
}

pub async fn cancel_login(ports: &Ports, session: &mut Session) {
    session.pending_login = None;
    session.login = LoginState::Idle;
    publish_panel(ports, session, None).await;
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
    ports
        .credential_store
        .save(&account, &credentials)
        .await
        .map_err(store_failure("save credentials"))?;
    let store = &ports.settings_store;
    store
        .save_current_account(Some(&account))
        .await
        .map_err(store_failure("save current account"))?;
    let settings = match store
        .load(&account)
        .await
        .map_err(store_failure("load settings"))?
    {
        Some(settings) => settings,
        None => {
            let defaults = Settings::default_for(account.clone());
            store
                .save(&defaults)
                .await
                .map_err(store_failure("save default settings"))?;
            defaults
        }
    };

    if session.account.as_ref() != Some(&account) {
        session.tracked = None;
        session.truncated = false;
        session.query = SearchQuery::parse("");
        session.sync = Default::default();
    }
    session.account = Some(account);
    session.avatar_url = Some(owner.avatar_url);
    session.scope = credentials.scope;
    session.settings = Some(settings);
    session.pending_login = None;
    session.login = LoginState::Done;
    session.sync.failure = None;
    publish_panel(ports, session, None).await;
    Ok(())
}

fn store_failure(step: &'static str) -> impl FnOnce(StoreError) -> LoginFailure {
    move |error| {
        eprintln!("{step}: {error}");
        LoginFailure::Unavailable
    }
}

impl From<AuthError> for LoginFailure {
    fn from(error: AuthError) -> Self {
        match error {
            AuthError::NotConfigured => Self::NotConfigured,
            AuthError::Offline => Self::Offline,
            AuthError::Unavailable => Self::Unavailable,
            AuthError::Denied | AuthError::Revoked | AuthError::Expired => Self::Denied,
        }
    }
}

#[cfg(test)]
mod tests;
