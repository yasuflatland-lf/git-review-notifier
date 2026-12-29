use crate::{
    shell::ShellActions,
    windows::{self, SettingsTitle},
};
use grn_domain::language::Locale;
pub use grn_infrastructure::tray::TRAY_ID;
use grn_infrastructure::{messages::Messages, tray::initial_image};
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tauri::{
    AppHandle, Manager,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

#[derive(Default)]
pub struct PanelClick(Mutex<Click>);

#[derive(Default)]
struct Click {
    blur: Option<Instant>,
    down: Option<Instant>,
}

impl PanelClick {
    pub fn blurred(&self) {
        self.0.lock().unwrap().blur = Some(Instant::now());
    }

    fn should_toggle(&self, button: MouseButtonState) -> bool {
        self.0.lock().unwrap().should_toggle(button, Instant::now())
    }
}

impl Click {
    // A tray press may blur and hide the panel before Down or between Down and Up.
    // Keep that decision through a long press. Linux can send Up alone.
    fn should_toggle(&mut self, button: MouseButtonState, now: Instant) -> bool {
        if button == MouseButtonState::Down {
            self.down = Some(now);
            return false;
        }
        let press = self.down.take().unwrap_or(now);
        self.blur
            .take()
            .is_none_or(|blur| press.saturating_duration_since(blur) >= Duration::from_millis(250))
    }
}

fn menu(app: &AppHandle, messages: &Messages, locale: &Locale) -> tauri::Result<Menu<tauri::Wry>> {
    let menu = Menu::new(app)?;
    for key in ["tray.open", "tray.refresh", "tray.settings", "tray.quit"] {
        menu.append(&MenuItem::with_id(
            app,
            key,
            messages.text(locale, key, &[]),
            true,
            None::<&str>,
        )?)?;
    }
    Ok(menu)
}

#[allow(dead_code, reason = "Called on locale changes in #36")]
pub async fn locale_changed(
    app: &AppHandle,
    messages: &Messages,
    locale: &Locale,
) -> tauri::Result<()> {
    let icon = app
        .tray_by_id(TRAY_ID)
        .ok_or_else(|| std::io::Error::other("Missing main tray icon"))?;
    icon.set_menu(Some(menu(app, messages, locale)?))?;
    let state = app.state::<SettingsTitle>();
    let mut title = state.0.lock().await;
    *title = messages.text(locale, "settings.title", &[]);
    if let Some(window) = app.get_webview_window("settings") {
        window.set_title(&title)?;
    }
    Ok(())
}

fn on_menu(app: &AppHandle, event: tauri::menu::MenuEvent) {
    let shell = app.state::<Arc<dyn ShellActions>>();
    match event.id.as_ref() {
        "tray.open" => {
            if let Err(error) = windows::show_panel(app) {
                eprintln!("Could not show panel: {error}");
            }
        }
        "tray.refresh" => shell.refresh(),
        "tray.settings" => {
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                if let Err(error) = windows::open_settings(&app, None).await {
                    eprintln!("Could not open settings: {error}");
                }
            });
        }
        "tray.quit" => shell.quit(),
        _ => (),
    }
}

pub fn install(app: &AppHandle, messages: &Messages, locale: &Locale) -> tauri::Result<()> {
    app.manage(SettingsTitle(
        messages.text(locale, "settings.title", &[]).into(),
    ));
    app.manage(PanelClick::default());
    TrayIconBuilder::with_id(TRAY_ID)
        .icon_templated(initial_image()?)
        .menu(&menu(app, messages, locale)?)
        .show_menu_on_left_click(false)
        .on_menu_event(on_menu)
        .on_tray_icon_event(|icon, event| {
            let app = icon.app_handle();
            if cfg!(windows) {
                tauri_plugin_positioner::on_tray_event(app, &event);
            }
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state,
                ..
            } = event
            {
                let toggle = app.state::<PanelClick>().should_toggle(button_state);
                if toggle && let Err(error) = windows::toggle_panel(app) {
                    eprintln!("Could not toggle panel: {error}");
                }
            }
        })
        .build(app)?;
    Ok(())
}

#[test]
fn one_toggle_per_click_unless_blur_already_closed_the_panel() {
    use MouseButtonState::*;
    let now = Instant::now();
    let later = now + Duration::from_secs(1);
    let mut click = Click::default();
    assert!(!click.should_toggle(Down, now));
    assert!(click.should_toggle(Up, now));
    click.blur = Some(now);
    assert!(!click.should_toggle(Down, now));
    assert!(!click.should_toggle(Up, later));
    assert!(!click.should_toggle(Down, now));
    click.blur = Some(now + Duration::from_millis(10));
    assert!(!click.should_toggle(Up, later));
    click.blur = Some(now);
    assert!(!click.should_toggle(Up, now));
    assert!(click.should_toggle(Up, now));
    click.blur = Some(now);
    assert!(click.should_toggle(Up, later));
}
