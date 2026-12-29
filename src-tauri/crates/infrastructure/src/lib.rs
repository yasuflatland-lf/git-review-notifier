//! Infrastructure layer. It may depend on the application and domain layers.
//! Adapters may use any libraries they need.

pub mod auth;
pub mod github;
pub mod messages;

#[test]
fn package_name_matches_layer() {
    assert_eq!(env!("CARGO_PKG_NAME"), "grn-infrastructure");
}
