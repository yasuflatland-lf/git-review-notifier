//! Infrastructure adapters for the application ports.

#[macro_use]
mod stored_enum;
mod account_file;
pub mod auth;
pub mod credential_store;
pub mod github;
pub mod messages;
pub mod notifier;
pub mod settings_store;
pub mod snapshot_store;

#[cfg(test)]
mod file_tests;

#[test]
fn package_name_matches_layer() {
    assert_eq!(env!("CARGO_PKG_NAME"), "grn-infrastructure");
}
