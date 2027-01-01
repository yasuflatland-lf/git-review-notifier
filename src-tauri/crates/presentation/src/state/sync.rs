use super::AppState;
use pr_nudger_application::{session::SyncOutcome, sync, sync_schedule::Trigger};

impl AppState {
    pub fn trigger(&self, trigger: Trigger) {
        self.sync.trigger(trigger);
    }

    pub(crate) async fn run_sync(&self, generation: u64) {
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
}
