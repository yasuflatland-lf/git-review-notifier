mod hotkey;

use async_trait::async_trait;
use pr_nudger_application::{errors::ShortcutError, ports::PanelShortcut};
use pr_nudger_domain::settings::Shortcut;
use pr_nudger_infrastructure::os::Os;
use std::sync::Mutex;
use tauri_plugin_global_shortcut::{Error, GlobalShortcutExt, Shortcut as HotKey, ShortcutState};
use tokio::sync::mpsc::Sender;

pub struct GlobalPanelShortcut {
    app: tauri::AppHandle,
    pressed: Sender<()>,
    os: Os,
    current: Mutex<Option<HotKey>>,
}

impl GlobalPanelShortcut {
    pub fn new(app: tauri::AppHandle, pressed: Sender<()>, os: Os) -> Self {
        Self {
            app,
            pressed,
            os,
            current: Mutex::new(None),
        }
    }

    fn register_hotkey(&self, hotkey: HotKey) -> Result<(), Error> {
        let pressed = self.pressed.clone();
        self.app
            .global_shortcut()
            .on_shortcut(hotkey, move |_, _, event| {
                if event.state == ShortcutState::Pressed {
                    let _ = pressed.try_send(());
                }
            })
    }
}

#[async_trait]
impl PanelShortcut for GlobalPanelShortcut {
    async fn register(&self, shortcut: Option<&Shortcut>) -> Result<(), ShortcutError> {
        if shortcut.is_some()
            && !hotkey::display_ready(self.os, std::env::var_os("DISPLAY").as_deref())
        {
            return Err(ShortcutError::Unsupported);
        }
        let new = shortcut
            .map(|shortcut| hotkey::convert(shortcut, self.os))
            .transpose()?;
        // Plugin calls can wait for the main thread. Release the lock first.
        let old = *self.current.lock().unwrap();
        let shortcuts = self.app.global_shortcut();
        let (current, result) = hotkey::change(
            old,
            new,
            |key| shortcuts.unregister(key),
            |key| self.register_hotkey(key),
        );
        *self.current.lock().unwrap() = current;
        result.map_err(hotkey::registration_error)
    }
}
