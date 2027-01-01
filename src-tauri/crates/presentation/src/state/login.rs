use super::AppState;
use pr_nudger_application::{
    credentials::SecretToken,
    errors::StoreError,
    log_out,
    login::{self, LoginStep},
    session::{LoginFailure, LoginState},
    sync_schedule::Trigger,
};
use pr_nudger_domain::settings::AccessScope;
use std::{sync::Arc, time::Duration};

impl AppState {
    pub async fn start_login(self: &Arc<Self>, scope: AccessScope) {
        let attempt = self.login_attempt.advance();
        let host = {
            let session = self.session.lock().await;
            session.host()
        };
        let code = login::request_code(&self.ports, &host, scope).await;

        let mut session = self.session.lock().await;
        if !self.login_attempt.is_current(attempt) {
            return;
        }
        login::show_code(&self.ports, &mut session, scope, code).await;
        if let Some(pending) = session.pending_login() {
            tokio::spawn(self.clone().poll(attempt, pending.code().interval));
        }
    }

    async fn poll(self: Arc<Self>, attempt: u64, mut delay: Duration) {
        loop {
            tokio::time::sleep(delay).await;
            let request = {
                let session = self.session.lock().await;
                if !self.login_attempt.is_current(attempt) {
                    return;
                }
                let Some(request) = login::begin_poll(&session) else {
                    return;
                };
                request
            };
            let response = login::poll(&self.ports, &request).await;

            let mut session = self.session.lock().await;
            if !self.login_attempt.is_current(attempt) {
                return;
            }
            match login::finish_poll(&self.ports, &mut session, &request, response).await {
                LoginStep::PollAgainAfter(interval) => delay = interval,
                LoginStep::Finished => {
                    if matches!(session.login_state(), LoginState::Done(_)) {
                        self.logged_in();
                    }
                    return;
                }
            }
        }
    }

    pub async fn cancel_login(&self) {
        self.login_attempt.advance();
        let mut session = self.session.lock().await;
        login::cancel_login(&self.ports, &mut session).await;
    }

    pub async fn login_with_token(&self, token: SecretToken) -> Result<(), LoginFailure> {
        let check = {
            let session = self.session.lock().await;
            login::begin_token_login(&session, token)
        };
        let owner = login::check_token(&self.ports, &check).await;

        let mut session = self.session.lock().await;
        login::finish_token_login(&self.ports, &mut session, check, owner).await?;
        self.login_attempt.advance();
        self.logged_in();
        Ok(())
    }

    fn logged_in(&self) {
        self.updates.request_announcement();
        self.sync.reset();
        self.trigger(Trigger::Refresh);
    }

    pub async fn log_out(&self) -> Result<(), StoreError> {
        let mut session = self.session.lock().await;
        log_out::log_out(&self.ports, &mut session).await?;
        self.login_attempt.advance();
        self.sync.reset();
        Ok(())
    }
}

#[cfg(test)]
mod tests;
