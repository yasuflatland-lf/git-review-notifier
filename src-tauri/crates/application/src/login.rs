use crate::{
    access_token::delete_credentials,
    credentials::{
        Credentials, DeviceLogin, LoginMethod, LoginPoll, PermissionChoice, SecretToken,
        TokenOwner, TokenScope,
    },
    errors::StoreError,
    ports::{CheckTokenError, PollLoginError, Ports, StartLoginError},
    session::{LoginFailure, Session, SignedIn},
    settings,
};
use pr_nudger_domain::{
    identity::{Account, Host},
    settings::{AccessScope, Settings},
};
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoginStep {
    PollAgainAfter(Duration),
    Finished,
}

/// One entry per `AccessScope::CHOICES`, in that order, for the session's host.
pub async fn permission_choices(ports: &Ports, session: &Session) -> Vec<PermissionChoice> {
    let host = session.host();
    let mut choices = Vec::with_capacity(AccessScope::CHOICES.len());
    for scope in AccessScope::CHOICES {
        choices.push(PermissionChoice {
            scope,
            details: ports.authentication.scope_details(&host, scope).await,
        });
    }
    choices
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
            session.show_code(code, scope);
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
    let pending = session.pending_login()?;
    Some(PollRequest {
        host: session.host(),
        code: pending.code().clone(),
        scope: pending.scope(),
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
    let Some(pending) = session.pending_login_mut() else {
        return LoginStep::Finished;
    };
    if pending.code().device_code != request.code.device_code {
        return LoginStep::Finished;
    }
    match response {
        PollResponse::NewCode(code) => show_code(ports, session, request.scope, code).await,
        PollResponse::Waiting => LoginStep::PollAgainAfter(pending.code().interval),
        PollResponse::SlowDown => {
            pending.slow_down(Duration::from_secs(5));
            LoginStep::PollAgainAfter(pending.code().interval)
        }
        PollResponse::Granted { credentials, owner } => {
            let owner = match owner {
                Ok(owner) => owner,
                Err(error) => return fail_login(ports, session, error.into()).await,
            };
            match complete_login(ports, session, request.host.clone(), owner, |scope| {
                Credentials {
                    scope,
                    ..credentials
                }
            })
            .await
            {
                Ok(()) => LoginStep::Finished,
                Err(error) => fail_login(ports, session, error).await,
            }
        }
        PollResponse::Failed(failure) => fail_login(ports, session, failure).await,
    }
}

async fn fail_login(ports: &Ports, session: &mut Session, failure: LoginFailure) -> LoginStep {
    session.fail_login(failure);
    crate::build_display::publish(ports, session).await;
    LoginStep::Finished
}

pub async fn cancel_login(ports: &Ports, session: &mut Session) {
    session.cancel_login();
    crate::build_display::publish(ports, session).await;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TokenCheck {
    host: Host,
    token: SecretToken,
}

pub fn begin_token_login(session: &Session, token: SecretToken) -> TokenCheck {
    TokenCheck {
        host: session.host(),
        token,
    }
}

pub async fn check_token(ports: &Ports, check: &TokenCheck) -> Result<TokenOwner, CheckTokenError> {
    ports
        .authentication
        .check_token(&check.host, &check.token)
        .await
}

pub async fn finish_token_login(
    ports: &Ports,
    session: &mut Session,
    check: TokenCheck,
    owner: Result<TokenOwner, CheckTokenError>,
) -> Result<(), LoginFailure> {
    complete_login(ports, session, check.host, owner?, |scope| Credentials {
        access_token: check.token,
        refresh_token: None,
        expires_at: None,
        scope,
        method: LoginMethod::PastedToken,
    })
    .await
}

async fn complete_login(
    ports: &Ports,
    session: &mut Session,
    host: Host,
    owner: TokenOwner,
    build_credentials: impl FnOnce(AccessScope) -> Credentials,
) -> Result<(), LoginFailure> {
    let scope = match owner.scope {
        TokenScope::Granted(scope) => scope,
        TokenScope::Missing(scope) => return Err(LoginFailure::MissingScope(scope)),
    };
    let credentials = build_credentials(scope);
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
    let previous = session.signed_in().map(SignedIn::account);
    let account_changed = previous != Some(&account);
    if account_changed && let Err(error) = store.save_current_account(Some(&account)).await {
        if let Err(error) = delete_credentials(ports, &account).await {
            tracing::warn!(%error, "Could not delete the new credentials");
        }
        return Err(store_failure("save current account")(error));
    }

    if needs_defaults && let Err(error) = store.save(&settings).await {
        tracing::warn!(%error, "Could not save default settings");
    }

    if account_changed && let Some(previous) = previous {
        if let Err(error) = delete_credentials(ports, previous).await {
            tracing::warn!(%error, "Could not delete the previous credentials");
        }
        if let Err(error) = ports.snapshot_store.delete(previous).await {
            tracing::warn!(%error, "Could not delete the previous snapshot");
        }
    }
    session.complete_login(settings, credentials.scope, Some(owner.avatar_url));
    crate::build_display::publish(ports, session).await;
    if let Some(signed_in) = session.signed_in() {
        settings::apply_to_system(ports, signed_in.settings()).await;
    }
    settings::publish(ports, session).await;
    Ok(())
}

fn store_failure(step: &'static str) -> impl FnOnce(StoreError) -> LoginFailure {
    move |error| {
        tracing::warn!(step, %error, "A store failed during login");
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
