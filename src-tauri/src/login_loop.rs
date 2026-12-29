use crate::state::AppState;
use grn_application::{
    build_display,
    credentials::SecretToken,
    login::{self, LoginStep},
    session::{LoginFailure, LoginState},
};
use grn_domain::settings::AccessScope;
use std::{sync::Arc, time::Duration};
use tokio::sync::watch;

impl AppState {
    pub async fn start_login(self: &Arc<Self>, scope: AccessScope) {
        let mut session = self.session.lock().await;
        self.login_attempt.send_replace(());
        login::start_login(&self.ports, &mut session, scope).await;
        if let LoginState::ShowingCode(code) = &session.login {
            tokio::spawn(
                self.clone()
                    .poll(self.login_attempt.subscribe(), code.interval),
            );
        }
    }

    async fn poll(self: Arc<Self>, mut cancelled: watch::Receiver<()>, mut delay: Duration) {
        loop {
            tokio::select! {
                _ = cancelled.changed() => return,
                _ = tokio::time::sleep(delay) => {}
            }
            let mut session = self.session.lock().await;
            if cancelled.has_changed().unwrap_or(true) {
                return;
            }
            match login::poll_login(&self.ports, &mut session).await {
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
        let mut session = self.session.lock().await;
        self.login_attempt.send_replace(());
        login::cancel_login(&self.ports, &mut session).await;
        build_display::publish(&self.ports, &session).await;
    }

    pub async fn login_with_token(&self, token: SecretToken) -> Result<(), LoginFailure> {
        let mut session = self.session.lock().await;
        login::login_with_token(&self.ports, &mut session, token).await?;
        self.login_attempt.send_replace(());
        self.logged_in(&session).await;
        Ok(())
    }
}
