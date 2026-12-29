//! Infrastructure layer. It may depend on the application and domain layers.
//! Adapters may use any libraries they need.

pub mod messages;

// Keep the application dependency until the first port has an adapter.
use grn_application as _;

#[test]
fn package_name_matches_layer() {
    assert_eq!(env!("CARGO_PKG_NAME"), "grn-infrastructure");
}
