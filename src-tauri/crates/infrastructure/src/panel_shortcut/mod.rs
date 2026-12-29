mod hotkey;

use async_trait::async_trait;
use grn_application::{errors::ShortcutError, ports::PanelShortcut};
use grn_domain::settings::Shortcut;
use std::sync::Mutex;
use tauri_plugin_global_shortcut::{Error, GlobalShortcutExt, Shortcut as HotKey, ShortcutState};
use tokio::sync::mpsc::Sender;

pub struct GlobalPanelShortcut {
    app: tauri::AppHandle,
    pressed: Sender<()>,
    current: Mutex<Option<HotKey>>,
}

impl GlobalPanelShortcut {
    pub fn new(app: tauri::AppHandle, pressed: Sender<()>) -> Self {
        Self {
            app,
            pressed,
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
        if cfg!(target_os = "linux")
            && shortcut.is_some()
            && !hotkey::x11_available(std::env::var_os("DISPLAY").as_deref())
        {
            return Err(ShortcutError::Unsupported);
        }
        let new = shortcut.map(hotkey::convert).transpose()?;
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
