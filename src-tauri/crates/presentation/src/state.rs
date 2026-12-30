use crate::{generation::Generation, seen_panel::SeenPanel, sync_runner::SyncRunner};
#[cfg(test)]
use grn_application::sync_schedule::NextRun;
use grn_application::{
    build_display,
    errors::StoreError,
    locale, log_out, panel_seen,
    ports::Ports,
    session::{Session, SyncOutcome},
    settings, sync,
    sync_schedule::{Tick, Trigger},
    view_state::{PanelState, SettingsState},
};
use grn_domain::language::Locale;
use std::sync::Arc;
use tokio::sync::{Mutex as AsyncMutex, mpsc};

pub struct AppState {
    pub ports: Ports,
    pub session: AsyncMutex<Session>,
    sync: SyncRunner,
    seen: Arc<SeenPanel>,
    pub(crate) login_attempt: Generation,
}

impl AppState {
    pub fn new(
        mut ports: Ports,
        session: Session,
        locale: &Locale,
    ) -> (Arc<Self>, mpsc::UnboundedReceiver<u64>) {
        let seen = Arc::new(SeenPanel::new(
            ports.screen_events.clone(),
            build_display::panel_state(&session, locale).access,
        ));
        ports.screen_events = seen.clone();
        let (sync, rx) = SyncRunner::new(ports.clock.clone());
        (
            Arc::new(Self {
                ports,
                session: AsyncMutex::new(session),
                sync,
                seen,
                login_attempt: Generation::default(),
            }),
            rx,
        )
    }

    pub async fn panel(&self) -> PanelState {
        let session = self.session.lock().await;
        let locale = locale::current_locale(&self.ports, &session).await;
        build_display::panel_state(&session, &locale)
    }

    pub async fn settings_state(&self) -> Option<SettingsState> {
        let session = self.session.lock().await;
        settings::settings_state(&self.ports, &session).await
    }

    #[cfg(test)]
    pub(crate) fn next_run(&self) -> NextRun {
        self.sync.next_run()
    }

    pub fn trigger(&self, trigger: Trigger) {
        self.sync.trigger(trigger);
    }

    pub fn tick(&self, previous: Option<Tick>, current: Tick) {
        self.sync.tick(previous, current);
    }

    pub async fn run_sync(&self, generation: u64) {
        let _guard = self.sync.guard(generation);
        let request = {
            let mut session = self.session.lock().await;
            if !self.sync.is_current(generation) {
                return;
            }
            let Some(request) = sync::begin(&self.ports, &mut session).await else {
                self.sync.reset();
                return;
            };
            request
        };

        let response = sync::fetch(&self.ports, &request).await;

        let mut session = self.session.lock().await;
        if !self.sync.is_current(generation) {
            return;
        }
        let Some(outcome) = sync::finish(
            &self.ports,
            &mut session,
            request,
            response,
            |outcome, now| self.sync.finished(generation, outcome, now),
        )
        .await
        else {
            self.sync.reset();
            return;
        };
        if let SyncOutcome::Failed(failure) = outcome {
            tracing::warn!(?failure, "Sync failed");
        }
    }

    pub async fn startup(&self, saved: bool) {
        let session = self.session.lock().await;
        if saved && let Some(signed_in) = session.signed_in() {
            settings::apply_to_system(&self.ports, signed_in.settings()).await;
        }
        build_display::publish(&self.ports, &session).await;
    }

    pub fn logged_in(&self) {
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

    // Capture what the viewer saw before a running sync can finish.
    pub fn panel_closed(self: &Arc<Self>) -> impl Future<Output = ()> + use<> {
        let closed_at = self.ports.clock.now();
        let seen = self.seen.access();
        let state = self.clone();
        async move {
            let mut session = state.session.lock().await;
            panel_seen::record_panel_seen(&state.ports, &mut session, closed_at, &seen).await;
        }
    }
}

#[cfg(test)]
mod model;
#[cfg(test)]
mod tests;
