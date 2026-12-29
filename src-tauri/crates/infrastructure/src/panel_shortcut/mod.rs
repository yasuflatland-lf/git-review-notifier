mod hotkey;

use async_trait::async_trait;
use grn_application::{errors::ShortcutError, ports::PanelShortcut};
use grn_domain::settings::Shortcut;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use tokio::sync::mpsc::Sender;

pub struct GlobalPanelShortcut {
    app: tauri::AppHandle,
    pressed: Sender<()>,
}

impl GlobalPanelShortcut {
    pub fn new(app: tauri::AppHandle, pressed: Sender<()>) -> Self {
        Self { app, pressed }
    }
}

#[async_trait]
impl PanelShortcut for GlobalPanelShortcut {
    async fn register(&self, shortcut: Option<&Shortcut>) -> Result<(), ShortcutError> {
        let hotkey = shortcut.map(hotkey::convert).transpose()?;
        let shortcuts = self.app.global_shortcut();
        shortcuts
            .unregister_all()
            .map_err(hotkey::registration_error)?;
        if let Some(hotkey) = hotkey {
            let pressed = self.pressed.clone();
            shortcuts
                .on_shortcut(hotkey, move |_, _, event| {
                    if event.state == ShortcutState::Pressed {
                        let _ = pressed.try_send(());
                    }
                })
                .map_err(hotkey::registration_error)?;
        }
        Ok(())
    }
}
