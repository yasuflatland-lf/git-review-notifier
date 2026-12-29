//! Infrastructure layer. It may depend on the application and domain layers.
//! Adapters may use any libraries they need.

pub mod browser;
pub mod clock;
pub mod login_item;
pub mod messages;
pub mod notifier;
pub mod panel_shortcut;
pub mod system_languages;
pub mod tray;

#[test]
fn package_name_matches_layer() {
    assert_eq!(env!("CARGO_PKG_NAME"), "grn-infrastructure");
}
