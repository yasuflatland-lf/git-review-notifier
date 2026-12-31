//! Rust presentation code that needs no Tauri type.
//! It may use the application and domain layers.

#[cfg(test)]
mod fixtures;
mod generation;
pub mod ipc;
pub mod notification_clicks;
mod seen_panel;
pub mod state;
pub mod sync_loop;
mod sync_runner;
mod update_runner;
