//! Rust presentation code that needs Tauri.

#![deny(clippy::print_stdout, clippy::print_stderr)]

pub mod actions;
pub mod ipc;
pub mod localized_tray;
mod panel_position;
mod panel_size;
pub mod panel_window;
pub mod settings_window;
pub mod text;
pub mod tray;

use pr_nudger_domain::language::Locale;
use tauri::{AppHandle, Manager, image::Image};
use text::ShellText;

/// Registers the settings window title and builds the tray icon with its menu.
pub fn install(
    app: &AppHandle,
    image: Image<'static>,
    text: &dyn ShellText,
    locale: &Locale,
) -> tauri::Result<()> {
    app.manage(settings_window::SettingsTitle::new(
        text.text(locale, settings_window::TITLE_KEY),
    ));
    tray::install(app, image, text, locale)
}
