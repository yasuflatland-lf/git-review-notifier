use async_trait::async_trait;
use pr_nudger_application::{errors::SystemError, ports::LoginItem};
use tauri_plugin_autostart::ManagerExt;

pub struct OsLoginItem {
    app: tauri::AppHandle,
}

impl OsLoginItem {
    pub fn new(app: tauri::AppHandle) -> Self {
        Self { app }
    }
}

#[async_trait]
impl LoginItem for OsLoginItem {
    async fn set_enabled(&self, enabled: bool) -> Result<(), SystemError> {
        let login = self.app.autolaunch();
        if enabled {
            login.enable()
        } else {
            login.disable()
        }
        .map_err(|error| SystemError::Failed(error.to_string()))
    }
}
