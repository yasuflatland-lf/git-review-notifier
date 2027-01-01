pub(crate) mod click;
mod menu;

use crate::{panel_window, text::ShellText};
use click::PanelClick;
use menu::{menu, on_menu};
use pr_nudger_domain::language::Locale;
use tauri::image::Image;
use tauri::{
    AppHandle, Manager,
    tray::{MouseButton, TrayIconBuilder, TrayIconEvent},
};

pub const TRAY_ID: &str = "main";

pub(crate) fn set_menu(
    app: &AppHandle,
    text: &dyn ShellText,
    locale: &Locale,
) -> tauri::Result<()> {
    let icon = app
        .tray_by_id(TRAY_ID)
        .ok_or_else(|| std::io::Error::other("Missing main tray icon"))?;
    icon.set_menu(Some(menu(app, text, locale)?))?;
    Ok(())
}

pub(crate) fn install(
    app: &AppHandle,
    image: Image<'static>,
    text: &dyn ShellText,
    locale: &Locale,
) -> tauri::Result<()> {
    app.manage(PanelClick::default());
    TrayIconBuilder::with_id(TRAY_ID)
        .icon_templated(image)
        .menu(&menu(app, text, locale)?)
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
                if toggle && let Err(error) = panel_window::toggle_panel(app) {
                    tracing::warn!(%error, "Could not toggle panel");
                }
            }
        })
        .build(app)?;
    Ok(())
}
