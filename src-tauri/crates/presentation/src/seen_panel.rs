use pr_nudger_application::{
    ports::ScreenEvents,
    view_state::{PanelAccess, PanelState, SettingsState},
};
use std::sync::{Arc, Mutex};

/// Forwards screen events and remembers the access state the panel last showed.
pub struct SeenPanel {
    events: Arc<dyn ScreenEvents>,
    access: Mutex<PanelAccess>,
}

impl SeenPanel {
    pub fn new(events: Arc<dyn ScreenEvents>, access: PanelAccess) -> Self {
        Self {
            events,
            access: Mutex::new(access),
        }
    }

    pub fn access(&self) -> PanelAccess {
        self.access.lock().unwrap().clone()
    }
}

#[async_trait::async_trait]
impl ScreenEvents for SeenPanel {
    async fn panel_changed(&self, state: &PanelState) {
        *self.access.lock().unwrap() = state.access.clone();
        self.events.panel_changed(state).await;
    }

    async fn settings_changed(&self, state: &SettingsState) {
        self.events.settings_changed(state).await;
    }
}
