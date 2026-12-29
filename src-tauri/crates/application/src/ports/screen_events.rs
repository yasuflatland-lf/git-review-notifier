use crate::view_state::{PanelState, SettingsState};
use async_trait::async_trait;

#[async_trait]
pub trait ScreenEvents: Send + Sync {
    async fn panel_changed(&self, state: &PanelState);
    async fn settings_changed(&self, state: &SettingsState);
}
