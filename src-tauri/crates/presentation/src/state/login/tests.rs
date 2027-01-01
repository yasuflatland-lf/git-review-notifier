use crate::fixtures::{device, granted, setup, setup_unscripted, token, token_owner};
use pr_nudger_application::{
    credentials::{Credentials, DeviceLogin, LoginPoll, ScopeDetails, SecretToken, TokenOwner},
    session::LoginState,
    testing::AuthenticationCall,
    view_state::PanelAccess,
};
use pr_nudger_domain::{identity::Host, settings::AccessScope};
use std::{sync::Arc, time::Duration};
use tokio::{task::yield_now, time::advance};

#[tokio::test(start_paused = true)]
async fn a_granted_device_login_triggers_a_sync() {
    let (d, state, mut runs) = setup();
    d.authentication.start_device_login.push(Ok(device(2)));
    d.authentication.poll_device_login.push(Ok(granted()));
    state.start_login(AccessScope::PublicOnly).await;
    yield_now().await;
    for (seconds, calls) in [(1, 1), (1, 3)] {
        advance(Duration::from_secs(seconds)).await;
        yield_now().await;
        assert_eq!(d.authentication.calls.get().len(), calls);
    }
    assert!(runs.try_recv().is_ok());
    assert_eq!(
        state.session().lock().await.login_state(),
        LoginState::Done(1)
    );
}

#[tokio::test(start_paused = true)]
async fn close_on_done_preserves_a_later_device_login() {
    let (d, state, _) = setup();
    state.login_with_token(token()).await.unwrap();
    let close = state.panel_closed();

    d.authentication.start_device_login.push(Ok(device(1)));
    d.authentication.poll_device_login.push(Ok(granted()));
    d.authentication.check_token.push(Ok(token_owner()));
    state.start_login(AccessScope::PublicOnly).await;
    yield_now().await;
    advance(Duration::from_secs(1)).await;
    yield_now().await;
    close.await;
    assert_eq!(
        state.panel().await.access,
        PanelAccess::Login(LoginState::Done(2))
    );
}

#[tokio::test(start_paused = true)]
async fn close_on_done_preserves_a_token_login_after_logout() {
    let (d, state, _) = setup();
    state.login_with_token(token()).await.unwrap();
    let close = state.panel_closed();
    state.log_out().await.unwrap();
    d.authentication.check_token.push(Ok(token_owner()));
    state.login_with_token(token()).await.unwrap();
    close.await;
    assert_eq!(
        state.panel().await.access,
        PanelAccess::Login(LoginState::Done(2))
    );
}

#[tokio::test(start_paused = true)]
async fn cancel_and_replacement_stop_a_poll_queued_on_the_session() {
    for replace in [false, true] {
        let (d, state, mut runs) = setup_unscripted();
        d.authentication.start_device_login.push(Ok(device(1)));
        state.start_login(AccessScope::PublicOnly).await;
        let guard = state.session().lock().await;
        yield_now().await;
        advance(Duration::from_secs(2)).await;
        yield_now().await;
        if replace {
            d.authentication.start_device_login.push(Ok(device(5)));
            tokio::join!(state.start_login(AccessScope::PublicOnly), async {
                drop(guard)
            });
        } else {
            tokio::join!(state.cancel_login(), async { drop(guard) });
        }
        let session = state.session().lock().await;
        assert!(session.signed_in().is_none());
        if replace {
            assert!(matches!(session.login_state(), LoginState::ShowingCode(_)));
        } else {
            assert_eq!(session.login_state(), LoginState::Idle);
        }
        assert!(runs.try_recv().is_err());
        assert!(
            !d.authentication
                .calls
                .get()
                .iter()
                .any(|call| matches!(call, AuthenticationCall::PollDeviceLogin(_)))
        );
    }
}

#[derive(Default)]
struct GatedAuthentication {
    started: tokio::sync::Notify,
    release: tokio::sync::Notify,
}

#[async_trait::async_trait]
impl pr_nudger_application::ports::Authentication for GatedAuthentication {
    async fn scope_details(&self, _: &Host, _: AccessScope) -> ScopeDetails {
        unreachable!()
    }

    async fn start_device_login(
        &self,
        _: &Host,
        _: AccessScope,
    ) -> Result<DeviceLogin, pr_nudger_application::ports::StartLoginError> {
        unreachable!()
    }

    async fn poll_device_login(
        &self,
        _: &DeviceLogin,
    ) -> Result<LoginPoll, pr_nudger_application::ports::PollLoginError> {
        unreachable!()
    }

    async fn check_token(
        &self,
        _: &Host,
        _: &SecretToken,
    ) -> Result<TokenOwner, pr_nudger_application::ports::CheckTokenError> {
        self.started.notify_one();
        self.release.notified().await;
        Ok(token_owner())
    }

    async fn renew(
        &self,
        _: &Host,
        _: &Credentials,
    ) -> Result<Credentials, pr_nudger_application::ports::RenewError> {
        unreachable!()
    }
}

#[tokio::test]
async fn the_session_is_free_while_a_token_is_checked() {
    use tokio::time::timeout;

    let (_, mut state, _) = setup_unscripted();
    let auth = Arc::new(GatedAuthentication::default());
    Arc::get_mut(&mut state).unwrap().ports_mut().authentication = auth.clone();
    let worker = state.clone();
    let task = tokio::spawn(async move { worker.login_with_token(token()).await });
    let limit = Duration::from_secs(1);
    timeout(limit, auth.started.notified()).await.unwrap();
    let session = timeout(limit, state.session().lock()).await.unwrap();
    assert!(session.signed_in().is_none());
    drop(session);
    let panel = timeout(limit, state.panel()).await.unwrap();
    assert_eq!(panel.access, PanelAccess::Login(LoginState::Idle));
    auth.release.notify_one();
    assert_eq!(task.await.unwrap(), Ok(()));
}
