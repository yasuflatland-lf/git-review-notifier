//! Rust presentation code that needs no Tauri type.
//! It may use the application and domain layers.

#[cfg(test)]
mod fixtures;
mod generation;
pub mod ipc;
mod login_loop;
pub mod notification_clicks;
pub mod restore;
mod seen_panel;
pub mod state;
pub mod sync_loop;
mod sync_runner;
