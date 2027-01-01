//! Application layer. The domain layer is the only other layer it may depend on.
//! It uses no async runtime.

#![deny(clippy::print_stdout, clippy::print_stderr)]

pub mod access_token;
pub mod build_display;
pub mod change_dark_appearance;
pub mod change_fading;
pub mod change_language;
pub mod collapse;
pub mod credentials;
pub mod errors;
pub mod fetched;
pub mod list_repositories;
pub mod locale;
pub mod log_out;
pub mod login;
pub mod mute_repository;
pub mod open_target;
pub mod panel_seen;
pub mod ports;
pub mod preview_pattern;
pub mod restore;
pub mod session;
pub mod settings;
pub mod switch_view;
pub mod sync;
pub mod sync_schedule;
pub mod tick;
pub mod update_check;
pub mod update_patterns;
pub mod update_schedule;
pub mod view_state;

#[cfg(any(test, feature = "test-support"))]
pub mod testing;

#[cfg(test)]
mod properties;
