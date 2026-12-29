//! Domain layer. It depends on no other layer and performs no input or output.
//! It depends on no Tauri, network, async runtime, or file library.

#[test]
fn package_name_matches_layer() {
    assert_eq!(env!("CARGO_PKG_NAME"), "grn-domain");
}
