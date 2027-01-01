use async_trait::async_trait;
use pr_nudger_application::ports::Browser;
use pr_nudger_domain::open_target::OpenTarget;
use tauri_plugin_opener::OpenerExt;

pub struct SystemBrowser {
    app: tauri::AppHandle,
}

impl SystemBrowser {
    pub fn new(app: tauri::AppHandle) -> Self {
        Self { app }
    }
}

#[async_trait]
impl Browser for SystemBrowser {
    async fn open(&self, target: &OpenTarget) {
        if let Err(error) = self.app.opener().open_url(target.as_str(), None::<&str>) {
            tracing::warn!(%error, "Failed to open the default browser");
        }
    }
}
