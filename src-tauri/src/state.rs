use grn_application::{
    build_display, log_out, login, panel_seen,
    ports::{Ports, ScreenEvents},
    session::{LoginState, Session, SyncOutcome},
    settings, sync,
    sync_schedule::{Decision, NextRun, SyncSchedule, Trigger},
    view_state::{PanelState, SettingsState},
};
use grn_domain::{language::Locale, settings::Settings, time::Timestamp};
use std::sync::{Arc, Mutex};
use tokio::sync::{Mutex as AsyncMutex, mpsc, watch};

struct Schedule {
    sync: SyncSchedule,
    next: NextRun,
    generation: u64,
}

struct Screens {
    events: Arc<dyn ScreenEvents>,
    last: Mutex<PanelState>,
}

#[async_trait::async_trait]
impl ScreenEvents for Screens {
    async fn panel_changed(&self, state: &PanelState) {
        *self.last.lock().unwrap() = state.clone();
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

impl AppState {
    pub fn new(
        mut ports: Ports,
        session: Session,
        locale: &Locale,
    ) -> (Arc<Self>, mpsc::UnboundedReceiver<u64>) {
        let screens = Arc::new(Screens {
            events: ports.screen_events.clone(),
            last: Mutex::new(build_display::panel_state(&session, locale)),
        });
        ports.screen_events = screens.clone();
        let schedule = Schedule {
            sync: SyncSchedule::new(),
            next: NextRun::At(ports.clock.now()),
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
        let Ok(session) = self.session.try_lock() else {
            return self.screens.last.lock().unwrap().clone();
        };
        let locale = build_display::current_locale(&self.ports, &session).await;
        build_display::panel_state(&session, &locale)
    }

    #[cfg(test)]
    fn next_run(&self) -> NextRun {
        self.schedule.lock().unwrap().next
    }

    pub fn trigger(&self, trigger: Trigger) {
        self.trigger_if(|_| Some(trigger));
    }

    // Check the due time and admit the run together. A sync can finish between ticks.
    pub fn trigger_if(&self, decide: impl FnOnce(NextRun) -> Option<Trigger>) {
        let mut schedule = self.schedule.lock().unwrap();
        if let Some(trigger) = decide(schedule.next)
            && schedule.sync.on_trigger(trigger, self.ports.clock.now()) == Decision::Start
        {
            let _ = self.runs.send(schedule.generation);
        }
    }

    fn reset_schedule(&self) {
        let mut schedule = self.schedule.lock().unwrap();
        schedule.sync = SyncSchedule::new();
        schedule.next = NextRun::WhenLoggedIn;
        schedule.generation += 1;
    }

    pub async fn run_sync(&self, generation: u64) {
        let mut session = self.session.lock().await;
        // Login or logout may have replaced the schedule while we waited.
        if generation != self.schedule.lock().unwrap().generation {
            return;
        }
        if session.account.is_none() {
            self.reset_schedule();
            return;
        }
        let outcome = sync::sync(&self.ports, &mut session).await;
        {
            let mut schedule = self.schedule.lock().unwrap();
            schedule.next = schedule.sync.on_finished(&outcome, self.ports.clock.now());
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

    pub async fn apply_settings(&self, settings: &Settings) {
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
        build_display::publish(&self.ports, session).await;
        self.publish_settings(session).await;
        self.trigger(Trigger::Refresh);
    }

    pub async fn log_out(&self) {
        let mut session = self.session.lock().await;
        self.login_attempt.send_replace(());
        log_out::log_out(&self.ports, &mut session).await;
        self.reset_schedule();
    }

    pub async fn panel_closed(&self, closed_at: Timestamp) {
        let mut session = self.session.lock().await;
        if matches!(session.login, LoginState::Done | LoginState::Failed(_)) {
            login::cancel_login(&self.ports, &mut session).await;
        }
        panel_seen::record_panel_seen(&self.ports, &mut session, closed_at).await;
    }
}

#[cfg(test)]
mod tests;
