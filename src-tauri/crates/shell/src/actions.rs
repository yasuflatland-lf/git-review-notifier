use crate::panel_window;
use pr_nudger_application::sync_schedule::Trigger;
use pr_nudger_domain::notification::NotificationTarget;
use pr_nudger_presentation::{notification_clicks::handle_clicks, state::AppState};
use std::sync::Arc;
use tauri::{AppHandle, async_runtime};
use tokio::sync::mpsc::Receiver;

pub trait ShellActions: Send + Sync {
    fn panel_opened(&self);
    fn panel_closed(&self);
    fn refresh(&self);
    fn quit(&self);
}

pub struct Actions {
    pub app: AppHandle,
    pub state: Arc<AppState>,
}

impl ShellActions for Actions {
    fn panel_opened(&self) {
        self.state.trigger(Trigger::PanelOpened);
    }
    fn panel_closed(&self) {
        async_runtime::spawn(self.state.panel_closed());
    }
    fn refresh(&self) {
        self.state.trigger(Trigger::Refresh);
    }
    fn quit(&self) {
        self.app.exit(0);
    }
}

pub fn listen(
    app: AppHandle,
    state: Arc<AppState>,
    clicks: Receiver<NotificationTarget>,
    mut presses: Receiver<()>,
) {
    let shortcut_app = app.clone();
    async_runtime::spawn(async move {
        while presses.recv().await.is_some() {
            if let Err(error) = panel_window::toggle_panel(&shortcut_app) {
                tracing::warn!(%error, "Could not toggle panel");
            }
        }
    });
    async_runtime::spawn(handle_clicks(state, clicks, move || {
        if let Err(error) = panel_window::show_panel(&app) {
            tracing::warn!(%error, "Could not show panel");
        }
    }));
}
