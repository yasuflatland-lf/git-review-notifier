//! Infrastructure adapters for the application ports.

#[macro_use]
mod stored_enum;
mod account_file;
pub mod auth;
pub mod browser;
pub mod clock;
pub mod credential_store;
pub mod github;
pub mod login_item;
pub mod messages;
pub mod notifier;
pub mod panel_shortcut;
pub mod settings_store;
pub mod snapshot_store;
pub mod system_languages;
pub mod tray;

#[cfg(test)]
mod file_tests;

#[test]
fn package_name_matches_layer() {
    assert_eq!(env!("CARGO_PKG_NAME"), "grn-infrastructure");
}
