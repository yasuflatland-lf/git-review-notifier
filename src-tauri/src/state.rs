#[cfg(test)]
use grn_application::sync_schedule::NextRun;
use grn_application::{
    build_display,
    errors::StoreError,
    locale, log_out, login, panel_seen,
    ports::{Ports, ScreenEvents},
    session::{LoginState, Session, SyncFailure, SyncOutcome},
    settings, sync,
    sync_schedule::{Decision, SyncSchedule, Tick, Trigger},
    view_state::{PanelAccess, PanelState, SettingsState},
};
use grn_domain::{language::Locale, settings::Settings};
use std::sync::{Arc, Mutex};
use tokio::sync::{Mutex as AsyncMutex, mpsc, watch};

struct Schedule {
    sync: SyncSchedule,
    generation: u64,
}

struct Screens {
    events: Arc<dyn ScreenEvents>,
    last: Mutex<PanelAccess>,
}

#[async_trait::async_trait]
impl ScreenEvents for Screens {
    async fn panel_changed(&self, state: &PanelState) {
        *self.last.lock().unwrap() = state.access.clone();
        self.events.panel_changed(state).await;
    }

    async fn settings_changed(&self, state: &SettingsState) {
        self.events.settings_changed(state).await;
    }
}

pub struct AppState {
    pub ports: Ports,
    pub session: AsyncMutex<Session>,
    screens: Arc<Screens>,
    schedule: Mutex<Schedule>,
    runs: mpsc::UnboundedSender<u64>,
    pub login_attempt: watch::Sender<()>,
}

/// Ends the run in the schedule when `run_sync` is left without reaching `on_finished`.
struct RunGuard<'a> {
    state: &'a AppState,
    generation: u64,
    finished: bool,
}

impl Drop for RunGuard<'_> {
    fn drop(&mut self) {
        if self.finished {
            return;
        }
        let Ok(mut schedule) = self.state.schedule.lock() else {
            return;
        };
        if self.generation != schedule.generation {
            return;
        }
        let now = self.state.ports.clock.now();
        schedule
            .sync
            .on_finished(&SyncOutcome::Failed(SyncFailure::GitHubFailing), now);
        drop(schedule);
        tracing::warn!("Sync stopped without a result");
    }
}

impl AppState {
    pub fn new(
        mut ports: Ports,
        session: Session,
        locale: &Locale,
    ) -> (Arc<Self>, mpsc::UnboundedReceiver<u64>) {
        let screens = Arc::new(Screens {
            events: ports.screen_events.clone(),
            last: Mutex::new(build_display::panel_state(&session, locale).access),
        });
        ports.screen_events = screens.clone();
        let schedule = Schedule {
            sync: SyncSchedule::starting_at(ports.clock.now()),
            generation: 0,
        };
        let (runs, rx) = mpsc::unbounded_channel();
        (
            Arc::new(Self {
                ports,
                session: AsyncMutex::new(session),
                screens,
                schedule: Mutex::new(schedule),
                runs,
                login_attempt: watch::channel(()).0,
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
    fn next_run(&self) -> NextRun {
        self.schedule.lock().unwrap().sync.next_run()
    }

    pub fn trigger(&self, trigger: Trigger) {
        let mut schedule = self.schedule.lock().unwrap();
        if schedule.sync.on_trigger(trigger, self.ports.clock.now()) == Decision::Start {
            let _ = self.runs.send(schedule.generation);
        }
    }

    // Check the due time and admit the run together. A sync can finish between ticks.
    pub fn tick(&self, previous: Option<Tick>, current: Tick) {
        let mut schedule = self.schedule.lock().unwrap();
        if schedule.sync.on_tick(previous, current) == Decision::Start {
            let _ = self.runs.send(schedule.generation);
        }
    }

    fn reset_schedule(&self) {
        let mut schedule = self.schedule.lock().unwrap();
        schedule.sync = SyncSchedule::waiting_for_login();
        schedule.generation += 1;
    }

    pub async fn run_sync(&self, generation: u64) {
        let mut guard = RunGuard {
            state: self,
            generation,
            finished: false,
        };
        let request = {
            let mut session = self.session.lock().await;
            if generation != self.schedule.lock().unwrap().generation {
                return;
            }
            let Some(request) = sync::begin(&self.ports, &mut session).await else {
                self.reset_schedule();
                return;
            };
            request
        };

        let response = sync::fetch(&self.ports, &request).await;

        let mut session = self.session.lock().await;
        if generation != self.schedule.lock().unwrap().generation {
            return;
        }
        let Some(outcome) = sync::finish(&self.ports, &mut session, request, response).await else {
            self.reset_schedule();
            return;
        };
        if let SyncOutcome::Failed(failure) = &outcome {
            tracing::warn!(?failure, "Sync failed");
        }
        {
            let mut schedule = self.schedule.lock().unwrap();
            schedule.sync.on_finished(&outcome, self.ports.clock.now());
            guard.finished = true;
            session.sync.failure = schedule.sync.visible_failure().cloned();
        }
        build_display::publish(&self.ports, &session).await;
        if outcome == SyncOutcome::Succeeded {
            self.publish_settings(&session).await;
        }
    }

    async fn publish_settings(&self, session: &Session) {
        if let Some(settings) = settings::settings_state(&self.ports, session).await {
            self.ports.screen_events.settings_changed(&settings).await;
        }
    }

    pub async fn startup(&self, saved: bool) {
        let session = self.session.lock().await;
        if saved && let Some(settings) = &session.settings {
            self.apply_settings(settings).await;
        }
        build_display::publish(&self.ports, &session).await;
    }

    async fn apply_settings(&self, settings: &Settings) {
        if let Err(error) = self
            .ports
            .login_item
            .set_enabled(settings.launch_at_login())
            .await
        {
            tracing::warn!(%error, "Could not apply launch at login");
        }
        if let Err(error) = self
            .ports
            .panel_shortcut
            .register(settings.shortcut())
            .await
        {
            tracing::warn!(%error, "Could not apply panel shortcut");
        }
    }

    pub async fn logged_in(&self, session: &Session) {
        self.reset_schedule();
        if let Some(settings) = &session.settings {
            self.apply_settings(settings).await;
        }
        self.publish_settings(session).await;
        self.trigger(Trigger::Refresh);
    }

    pub async fn log_out(&self) -> Result<(), StoreError> {
        let mut session = self.session.lock().await;
        log_out::log_out(&self.ports, &mut session).await?;
        self.login_attempt.send_replace(());
        self.reset_schedule();
        Ok(())
    }

    // Capture what the viewer saw before a running sync can finish.
    pub fn panel_closed(self: &Arc<Self>) -> impl Future<Output = ()> + use<> {
        let closed_at = self.ports.clock.now();
        let seen = match &*self.screens.last.lock().unwrap() {
            PanelAccess::Login(login @ (LoginState::Done | LoginState::Failed(_))) => {
                Some(login.clone())
            }
            _ => None,
        };
        let state = self.clone();
        async move {
            let mut session = state.session.lock().await;
            if seen.as_ref() == Some(&session.login) {
                login::cancel_login(&state.ports, &mut session).await;
            }
            panel_seen::record_panel_seen(&state.ports, &mut session, closed_at).await;
        }
    }
}

#[cfg(test)]
mod tests;
