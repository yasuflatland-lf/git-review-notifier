use crate::state::AppState;
use grn_application::{
    credentials::SecretToken,
    login::{self, LoginStep},
    session::{LoginFailure, LoginState},
};
use grn_domain::settings::AccessScope;
use std::{sync::Arc, time::Duration};
use tokio::sync::watch;

impl AppState {
    pub async fn start_login(self: &Arc<Self>, scope: AccessScope) {
        self.login_attempt.send_replace(());
        let host = {
            let session = self.session.lock().await;
            login::login_host(&session)
        };
        let code = login::request_code(&self.ports, &host, scope).await;

        let mut session = self.session.lock().await;
        // Another start may have installed a poller while we waited.
        self.login_attempt.send_replace(());
        login::show_code(&self.ports, &mut session, scope, code).await;
        if let Some(pending) = &session.pending_login {
            tokio::spawn(
                self.clone()
                    .poll(self.login_attempt.subscribe(), pending.code.interval),
            );
        }
    }

    async fn poll(self: Arc<Self>, mut cancelled: watch::Receiver<()>, mut delay: Duration) {
        loop {
            tokio::select! {
                _ = cancelled.changed() => return,
                _ = tokio::time::sleep(delay) => {}
            }
            let request = {
                let session = self.session.lock().await;
                if cancelled.has_changed().unwrap_or(true) {
                    return;
                }
                let Some(request) = login::begin_poll(&session) else {
                    return;
                };
                request
            };
            let response = login::poll(&self.ports, &request).await;

            let mut session = self.session.lock().await;
            if cancelled.has_changed().unwrap_or(true) {
                return;
            }
            match login::finish_poll(&self.ports, &mut session, &request, response).await {
                LoginStep::PollAgainAfter(interval) => delay = interval,
                LoginStep::Finished => {
                    if session.login == LoginState::Done {
                        self.logged_in(&session).await;
                    }
                    return;
                }
            }
        }
    }

    pub async fn cancel_login(&self) {
        self.login_attempt.send_replace(());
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
        self.login_attempt.send_replace(());
        self.logged_in(&session).await;
        Ok(())
    }
}
