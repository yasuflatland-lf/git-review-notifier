//! Domain layer. It depends on no other layer and performs no input or output.
//! It depends on no Tauri, network, async runtime, or file library.

pub mod activity;
pub mod appearance;
pub mod attention;
pub mod departure;
pub mod display;
pub mod error;
pub mod fading;
pub mod grouping;
pub mod identity;
pub mod language;
pub mod marked_text;
pub mod merge_readiness;
mod mirror_enum;
pub mod notification;
pub mod open_target;
pub mod pull_request;
pub mod refresh;
pub mod repository_list;
pub mod search;
pub mod section;
pub mod settings;
pub mod time;
pub mod tracking;
pub mod update;
