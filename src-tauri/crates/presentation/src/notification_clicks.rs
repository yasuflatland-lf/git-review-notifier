use crate::state::AppState;
use grn_application::open_target;
use grn_domain::notification::NotificationTarget;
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
