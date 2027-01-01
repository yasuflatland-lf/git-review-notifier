use crate::text::ShellText;
use crate::{settings_window, tray};
use pr_nudger_application::{ports::Tray, view_state::TrayState};
use pr_nudger_domain::language::Locale;
use std::sync::Arc;
use tauri::AppHandle;
use tokio::sync::Mutex;

pub struct LocalizedTray {
    app: AppHandle,
    text: Arc<dyn ShellText>,
    tray: Arc<dyn Tray>,
    locale: Mutex<Locale>,
}

impl LocalizedTray {
    pub fn new(
        app: AppHandle,
        text: Arc<dyn ShellText>,
        tray: Arc<dyn Tray>,
        locale: Locale,
    ) -> Self {
        Self {
            app,
            text,
            tray,
            locale: Mutex::new(locale),
        }
    }

    async fn locale_changed(&self, locale: &Locale) -> tauri::Result<()> {
        tray::set_menu(&self.app, self.text.as_ref(), locale)?;
        let title = self.text.text(locale, settings_window::TITLE_KEY);
        settings_window::set_title(&self.app, title).await
    }
}

#[async_trait::async_trait]
impl Tray for LocalizedTray {
    async fn show(&self, state: &TrayState, locale: &Locale) {
        self.tray.show(state, locale).await;
        let mut last = self.locale.lock().await;
        if *last != *locale {
            match self.locale_changed(locale).await {
                Ok(()) => *last = locale.clone(),
                Err(error) => tracing::warn!(%error, "Could not update tray language"),
            }
        }
    }
}
