use super::appearance::appearance;
use super::{TRAY_ID, image};
use crate::messages::{MessageArg, Messages};
use crate::os::Os;
use async_trait::async_trait;
use grn_application::{ports::Tray, view_state::TrayState};
use grn_domain::language::Locale;
use std::sync::Arc;

pub struct TauriTray {
    app: tauri::AppHandle,
    messages: Arc<Messages>,
    os: Os,
}

impl TauriTray {
    pub fn new(app: tauri::AppHandle, messages: Arc<Messages>, os: Os) -> Self {
        Self { app, messages, os }
    }
}

#[async_trait]
impl Tray for TauriTray {
    async fn show(&self, state: &TrayState, locale: &Locale) {
        let Some(icon) = self.app.tray_by_id(TRAY_ID) else {
            eprintln!("Missing main tray icon");
            return;
        };
        let appearance = appearance(state, self.os);
        let tooltip = appearance.tooltip.map(|(key, count)| {
            self.messages
                .text(locale, key, &[("count", MessageArg::Number(count.into()))])
        });
        // Tauri sets the template flag with the image on macOS and uses a plain icon elsewhere.
        let update = image(&appearance.image, self.os)
            .and_then(|image| icon.set_icon_templated(Some(image)));
        for (part, result) in [
            ("image", update),
            ("title", icon.set_title(appearance.title)),
            ("tooltip", icon.set_tooltip(tooltip)),
        ] {
            if let Err(error) = result {
                eprintln!("Could not update tray {part}: {error}");
            }
        }
    }
}
