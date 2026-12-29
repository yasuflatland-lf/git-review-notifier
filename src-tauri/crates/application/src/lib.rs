//! Application layer. The domain layer is the only other layer it may depend on.
//! It uses no async runtime.

pub mod build_display;
pub mod credentials;
pub mod errors;
pub mod fetched;
pub mod open_target;
pub mod panel_seen;
pub mod ports;
pub mod session;
pub mod view_state;

#[cfg(any(test, feature = "test-support"))]
pub mod testing;
