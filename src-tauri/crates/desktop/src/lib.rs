//! Infrastructure adapters that need a Tauri app handle.

pub mod browser;
pub mod login_item;
pub mod notifier;
pub mod panel_shortcut;
#[cfg(test)]
mod proptest_config;
pub mod tray;
