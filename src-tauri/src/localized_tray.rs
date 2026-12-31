use crate::{settings_window, tray};
use grn_application::{ports::Tray, view_state::TrayState};
use grn_domain::language::Locale;
use grn_infrastructure::messages::Messages;
use std::sync::Arc;
use tauri::AppHandle;
use tokio::sync::Mutex;

pub(crate) struct LocalizedTray {
    app: AppHandle,
    messages: Arc<Messages>,
    tray: Arc<dyn Tray>,
    locale: Mutex<Locale>,
}

impl LocalizedTray {
    pub(crate) fn new(
        app: AppHandle,
        messages: Arc<Messages>,
        tray: Arc<dyn Tray>,
        locale: Locale,
    ) -> Self {
        Self {
            app,
            messages,
            tray,
            locale: Mutex::new(locale),
        }
    }

    async fn locale_changed(&self, locale: &Locale) -> tauri::Result<()> {
        tray::set_menu(&self.app, &self.messages, locale)?;
        let title = self.messages.text(locale, settings_window::TITLE_KEY, &[]);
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
