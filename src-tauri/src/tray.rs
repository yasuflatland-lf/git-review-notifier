use crate::{
    shell::ShellActions,
    windows::{self, SettingsTitle},
};
pub use grn_desktop::tray::TRAY_ID;
use grn_desktop::tray::initial_image;
use grn_domain::language::Locale;
use grn_infrastructure::{messages::Messages, os::Os};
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
                tracing::warn!(%error, "Could not show panel");
            }
        }
        "tray.refresh" => shell.refresh(),
        "tray.settings" => {
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                if let Err(error) = windows::open_settings(&app).await {
                    tracing::warn!(%error, "Could not open settings");
                }
            });
        }
        "tray.quit" => shell.quit(),
        _ => (),
    }
}

pub fn install(app: &AppHandle, messages: &Messages, locale: &Locale, os: Os) -> tauri::Result<()> {
    app.manage(SettingsTitle(
        messages.text(locale, "settings.title", &[]).into(),
    ));
    app.manage(PanelClick::default());
    TrayIconBuilder::with_id(TRAY_ID)
        .icon(initial_image(os)?)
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
                    tracing::warn!(%error, "Could not toggle panel");
                }
            }
        })
        .build(app)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::{collection::vec, prelude::*, sample::select};

    #[derive(Clone, Debug)]
    enum Event {
        Down,
        Up,
        Blur,
    }

    fn event() -> impl Strategy<Value = (Event, u64)> {
        (
            select(vec![Event::Down, Event::Up, Event::Blur]),
            select(vec![0, 10, 249, 250, 1000]),
        )
    }

    proptest! {
        #![proptest_config(ProptestConfig {
            cases: 256,
            failure_persistence: None,
            ..ProptestConfig::default()
        })]

        #[test]
        fn a_click_toggles_unless_blur_closed_the_panel(events in vec(event(), 1..=8)) {
            let mut click = Click::default();
            let start = Instant::now();
            let mut elapsed = 0;
            let mut down = None;
            let mut blur = None;
            for (event, delay) in events {
                elapsed += delay;
                let now = start + Duration::from_millis(elapsed);
                match event {
                    Event::Blur => {
                        click.blur = Some(now);
                        blur = Some(elapsed);
                    }
                    Event::Down => {
                        down = Some(elapsed);
                        prop_assert!(!click.should_toggle(MouseButtonState::Down, now));
                    }
                    Event::Up => {
                        let press = down.take().unwrap_or(elapsed);
                        let expected = blur.take().is_none_or(|time| press >= time + 250);
                        prop_assert_eq!(click.should_toggle(MouseButtonState::Up, now), expected);
                    }
                }
            }
        }
    }
}
