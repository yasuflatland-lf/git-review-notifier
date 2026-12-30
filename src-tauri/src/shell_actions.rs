use crate::{shell::ShellActions, state::AppState, windows};
use grn_application::{open_target, sync_schedule::Trigger};
use grn_domain::notification::NotificationTarget;
use std::sync::Arc;
use tauri::{AppHandle, async_runtime};
use tokio::sync::mpsc::Receiver;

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
            if let Err(error) = windows::toggle_panel(&shortcut_app) {
                tracing::warn!(%error, "Could not toggle panel");
            }
        }
    });
    async_runtime::spawn(handle_clicks(state, clicks, move || {
        if let Err(error) = windows::show_panel(&app) {
            tracing::warn!(%error, "Could not show panel");
        }
    }));
}

pub(crate) async fn handle_clicks(
    state: Arc<AppState>,
    mut clicks: Receiver<NotificationTarget>,
    mut show_panel: impl FnMut(),
) {
    while let Some(target) = clicks.recv().await {
        match target {
            NotificationTarget::Panel => show_panel(),
            NotificationTarget::Open(target) => {
                let state = state.clone();
                tokio::spawn(async move {
                    let session = state.session.lock().await;
                    if let Err(error) =
                        open_target::open_target(&state.ports, &session, target.as_str()).await
                    {
                        tracing::warn!(%error, "Could not open notification target");
                    }
                });
            }
        }
    }
}

#[cfg(test)]
mod tests;
