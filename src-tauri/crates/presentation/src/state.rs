mod login;
mod sync;
mod updates;
mod viewer;

use crate::{
    generation::Generation, seen_panel::SeenPanel, sync_runner::SyncRunner,
    update_runner::UpdateRunner,
};
#[cfg(test)]
use pr_nudger_application::sync_schedule::{NextRun, Trigger};
use pr_nudger_application::{build_display, ports::Ports, restore, session::Session, tick::Tick};
use pr_nudger_domain::language::{Locale, ShippedLocales};
use std::sync::Arc;
use tokio::sync::{Mutex as AsyncMutex, mpsc};

pub struct AppState {
    ports: Ports,
    session: AsyncMutex<Session>,
    shipped_locales: ShippedLocales,
    sync: SyncRunner,
    updates: UpdateRunner,
    seen: Arc<SeenPanel>,
    login_attempt: Generation,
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
        let shipped_locales = session.shipped_locales().clone();
        let updates = UpdateRunner::new(session.running_version().is_some(), ports.clock.now());
        let (sync, rx) = SyncRunner::new(ports.clock.clone());
        (
            Arc::new(Self {
                ports,
                session: AsyncMutex::new(session),
                shipped_locales,
                sync,
                updates,
                seen,
                login_attempt: Generation::default(),
            }),
            rx,
        )
    }

    pub fn shipped_locales(&self) -> &ShippedLocales {
        &self.shipped_locales
    }

    pub async fn startup(&self, saved: bool) {
        let session = self.session.lock().await;
        restore::show_restored(&self.ports, &session, saved).await;
    }

    pub(crate) async fn tick(self: &Arc<Self>, previous: Option<Tick>) -> Tick {
        let tick = Tick {
            now: self.ports.clock.now(),
            online: self.ports.network_probe.has_route().await,
        };
        self.sync.tick(previous, tick);
        if self.updates.due(tick) {
            let state = self.clone();
            tokio::spawn(async move { state.run_update_check().await });
        }
        if self.updates.take_announcement_request() {
            let state = self.clone();
            tokio::spawn(async move { state.announce_update().await });
        }
        tick
    }

    #[cfg(test)]
    pub(crate) fn session(&self) -> &AsyncMutex<Session> {
        &self.session
    }

    #[cfg(test)]
    pub(crate) fn ports_mut(&mut self) -> &mut Ports {
        &mut self.ports
    }

    #[cfg(test)]
    pub(crate) fn next_run(&self) -> NextRun {
        self.sync.next_run()
    }
}

#[cfg(test)]
mod model;
#[cfg(test)]
mod restore_tests;
#[cfg(test)]
mod tests;
