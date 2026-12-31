pub(crate) mod click;
mod menu;

use crate::panel_window;
use click::PanelClick;
pub use grn_desktop::tray::TRAY_ID;
use grn_desktop::tray::initial_image;
use grn_domain::language::Locale;
use grn_infrastructure::{messages::Messages, os::Os};
use menu::{menu, on_menu};
use tauri::{
    AppHandle, Manager,
    tray::{MouseButton, TrayIconBuilder, TrayIconEvent},
};

pub(crate) fn set_menu(app: &AppHandle, messages: &Messages, locale: &Locale) -> tauri::Result<()> {
    let icon = app
        .tray_by_id(TRAY_ID)
        .ok_or_else(|| std::io::Error::other("Missing main tray icon"))?;
    icon.set_menu(Some(menu(app, messages, locale)?))?;
    Ok(())
}

pub(crate) fn install(
    app: &AppHandle,
    messages: &Messages,
    locale: &Locale,
    os: Os,
) -> tauri::Result<()> {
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
                if toggle && let Err(error) = panel_window::toggle_panel(app) {
                    tracing::warn!(%error, "Could not toggle panel");
                }
            }
        })
        .build(app)?;
    Ok(())
}
