use crate::state::AppState;
use pr_nudger_domain::notification::NotificationTarget;
use std::sync::Arc;
use tokio::sync::mpsc::Receiver;

pub async fn handle_clicks(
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
                    if let Err(error) = state.open_target(target.as_str()).await {
                        tracing::warn!(%error, "Could not open notification target");
                    }
                });
            }
        }
    }
}

#[cfg(test)]
mod tests;
