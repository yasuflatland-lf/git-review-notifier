//! Application layer. The domain layer is the only other layer it may depend on.
//! It uses no async runtime.

// This import keeps Cargo from reporting an unused dependency until the layer has code.
use grn_domain as _;

#[test]
fn package_name_matches_layer() {
    assert_eq!(env!("CARGO_PKG_NAME"), "grn-application");
}
