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
    sync_schedule::Trigger,
    tick::Tick,
    update_check,
    update_schedule::UpdateSchedule,
    view_state::{PanelState, SettingsState},
};
use grn_domain::language::Locale;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};
use tokio::sync::{Mutex as AsyncMutex, mpsc};

pub struct AppState {
    pub ports: Ports,
    pub session: AsyncMutex<Session>,
    sync: SyncRunner,
    update_schedule: Option<Mutex<UpdateSchedule>>,
    announce_requested: AtomicBool,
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
        let update_schedule = session
            .running_version()
            .map(|_| Mutex::new(UpdateSchedule::starting_at(ports.clock.now())));
        let (sync, rx) = SyncRunner::new(ports.clock.clone());
        (
            Arc::new(Self {
                ports,
                session: AsyncMutex::new(session),
                sync,
                update_schedule,
                announce_requested: AtomicBool::new(false),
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

    pub fn update_due(&self, tick: Tick) -> bool {
        self.update_schedule
            .as_ref()
            .is_some_and(|schedule| schedule.lock().unwrap().on_tick(tick))
    }

    pub async fn run_update_check(&self) {
        let Some(schedule) = &self.update_schedule else {
            return;
        };
        let result = update_check::check(&self.ports).await;
        let succeeded = result.is_ok();
        if let Ok(latest) = result {
            let mut session = self.session.lock().await;
            update_check::record(&self.ports, &mut session, latest).await;
        }
        schedule
            .lock()
            .unwrap()
            .on_finished(succeeded, self.ports.clock.now());
    }

    pub fn take_announce_request(&self) -> bool {
        self.announce_requested.swap(false, Ordering::Relaxed)
    }

    pub async fn announce_update(&self) {
        let mut session = self.session.lock().await;
        update_check::announce(&self.ports, &mut session).await;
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
        self.announce_requested.store(true, Ordering::Relaxed);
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
