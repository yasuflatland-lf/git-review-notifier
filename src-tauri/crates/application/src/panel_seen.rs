use crate::{
    build_display::publish,
    ports::Ports,
    session::{LoginState, Session},
    view_state::PanelAccess,
};
use pr_nudger_domain::{search::SearchQuery, time::Timestamp};

/// The caller captures `closed_at` and `seen` when the panel closes, before waiting for anything.
pub async fn record_panel_seen(
    ports: &Ports,
    session: &mut Session,
    closed_at: Timestamp,
    seen: &PanelAccess,
) {
    if let PanelAccess::Login(login @ (LoginState::Done(_) | LoginState::Failed(_))) = seen
        && session.login_state() == *login
    {
        session.reset_login();
    }
    if let Some(signed_in) = session.signed_in_mut() {
        signed_in.set_query(SearchQuery::empty());
        let tracked = signed_in.tracked_mut();
        tracked.record_panel_closed(closed_at);
        if let Err(error) = ports.snapshot_store.save(tracked).await {
            tracing::warn!(%error, "Could not save the snapshot");
        }
    }
    publish(ports, session).await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        errors::StoreError,
        testing::{
            Doubles, ScreenEventsCall, SnapshotStoreCall, first_row_shows_dot, with_request,
        },
    };

    #[tokio::test]
    async fn closing_before_first_sync_saves_the_close_time_without_a_snapshot() {
        let doubles = Doubles::default();
        let mut session = crate::testing::signed_in();
        let closed_at = Timestamp::new(20);
        record_panel_seen(
            &doubles.ports(),
            &mut session,
            closed_at,
            &PanelAccess::LoggedIn,
        )
        .await;
        let tracked = session.signed_in().unwrap().tracked();
        assert_eq!(tracked.panel_closed_at(), Some(closed_at));
        assert!(tracked.snapshot().is_none());
        assert_eq!(
            doubles.snapshot_store.calls.get(),
            [SnapshotStoreCall::Save(Box::new(tracked.clone()))]
        );
    }

    #[test]
    fn closing_leaves_only_the_login_screen_the_viewer_saw() {
        use crate::{
            session::{LoginCode, LoginFailure, LoginState::*},
            testing::{fixtures::device_login, strategies},
            view_state::PanelAccess::{LoggedIn, Login},
        };

        let failed = Failed(LoginFailure::Offline);
        let showing = ShowingCode(LoginCode::from(&device_login()));

        strategies::runtime().block_on(async {
            for seen in [
                LoggedIn,
                Login(Idle),
                Login(showing.clone()),
                Login(failed.clone()),
                Login(Failed(LoginFailure::Denied)),
                Login(Done(1)),
                Login(Done(2)),
            ] {
                for current in [Idle, showing.clone(), failed.clone(), Done(1)] {
                    let expected = match &seen {
                        Login(state @ (Failed(_) | Done(_))) if *state == current => Idle,
                        _ => current.clone(),
                    };
                    let doubles = Doubles::default();
                    let mut session = crate::testing::signed_in();
                    let current_account = session.signed_in().unwrap();
                    let scope = current_account.scope();
                    match current {
                        Done(_) => {
                            session.complete_login(current_account.settings().clone(), scope, None)
                        }
                        Failed(error) => session.fail_login(error),
                        ShowingCode(_) => session.show_code(device_login(), scope),
                        Idle => session.cancel_login(),
                    }
                    let pending = session.pending_login().cloned();
                    record_panel_seen(&doubles.ports(), &mut session, Timestamp::new(20), &seen)
                        .await;
                    assert_eq!(session.login_state(), expected);
                    assert_eq!(session.pending_login().cloned(), pending);
                    assert!(matches!(
                        doubles.screen_events.calls.get().as_slice(),
                        [ScreenEventsCall::PanelChanged(_)]
                    ));
                }
            }
        });
    }

    #[tokio::test]
    async fn delayed_panel_close_keeps_dots_for_later_activity() {
        let doubles = Doubles::default();
        let closed_at = Timestamp::new(5);
        let mut session = with_request("kai", true);
        record_panel_seen(
            &doubles.ports(),
            &mut session,
            closed_at,
            &PanelAccess::LoggedIn,
        )
        .await;
        assert!(first_row_shows_dot(&session));
        assert!(doubles.tray.calls.get()[0].0.new_activity);
    }

    #[tokio::test]
    async fn closing_saves_the_time_and_clears_search_and_both_dots() {
        let doubles = Doubles::default();
        let closed_at = Timestamp::new(20);
        let mut session = with_request("kai", true);
        session
            .signed_in_mut()
            .unwrap()
            .set_query(SearchQuery::parse("retry"));
        assert!(first_row_shows_dot(&session));
        record_panel_seen(
            &doubles.ports(),
            &mut session,
            closed_at,
            &PanelAccess::LoggedIn,
        )
        .await;
        assert!(session.signed_in().unwrap().query().is_empty());
        let calls = doubles.screen_events.calls.get();
        let Some(ScreenEventsCall::PanelChanged(state)) = calls.last() else {
            panic!("Expected a panel update");
        };
        assert!(state.query.is_empty());
        assert_eq!(state.tree.match_count(), None);
        assert!(!first_row_shows_dot(&session));
        assert!(!doubles.tray.calls.get()[0].0.new_activity);
        let saved = session.signed_in().unwrap().tracked().clone();
        assert_eq!(saved.panel_closed_at(), Some(closed_at));
        assert_eq!(
            doubles.snapshot_store.calls.get(),
            [SnapshotStoreCall::Save(Box::new(saved))]
        );
    }

    #[tokio::test]
    async fn failed_save_still_records_the_panel_close_and_publishes() {
        let doubles = Doubles::default();
        let ports = doubles.ports();
        let mut session = with_request("kai", true);
        doubles
            .snapshot_store
            .save
            .push(Err(StoreError::Failed("full".into())));

        record_panel_seen(
            &ports,
            &mut session,
            Timestamp::new(20),
            &PanelAccess::LoggedIn,
        )
        .await;
        assert_eq!(
            session.signed_in().unwrap().tracked().panel_closed_at(),
            Some(Timestamp::new(20))
        );
        assert!(matches!(
            doubles.screen_events.calls.get().as_slice(),
            [ScreenEventsCall::PanelChanged(_)]
        ));
    }
}
