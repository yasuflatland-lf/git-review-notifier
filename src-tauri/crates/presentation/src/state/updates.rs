use super::AppState;
use pr_nudger_application::update_check;

impl AppState {
    pub(super) async fn run_update_check(&self) {
        if !self.updates.is_enabled() {
            return;
        }
        let result = update_check::check(&self.ports).await;
        let succeeded = result.is_ok();
        if let Ok(latest) = result {
            let mut session = self.session.lock().await;
            update_check::record(&self.ports, &mut session, latest).await;
        }
        self.updates.finished(succeeded, self.ports.clock.now());
    }

    pub(super) async fn announce_update(&self) {
        let mut session = self.session.lock().await;
        update_check::announce(&self.ports, &mut session).await;
    }
}
