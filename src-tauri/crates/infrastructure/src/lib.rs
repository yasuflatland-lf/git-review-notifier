//! Infrastructure layer. It may depend on the application and domain layers.
//! Adapters may use any libraries they need.

// These imports keep Cargo from reporting unused dependencies until the layer has code.
use grn_application as _;
use grn_domain as _;

#[test]
fn package_name_matches_layer() {
    assert_eq!(env!("CARGO_PKG_NAME"), "grn-infrastructure");
}
