//! Rust side of the presentation layer and the composition root.
//! Presentation may use Tauri and the application layer. The composition root
//! may also depend on the domain and infrastructure layers.

// These imports keep Cargo from reporting unused dependencies until the layers have code.
use grn_application as _;
use grn_domain as _;
use grn_infrastructure as _;
use tauri_plugin_opener as _;

fn context() -> tauri::Context<tauri::Wry> {
    tauri::generate_context!()
}

pub fn run() {
    tauri::Builder::default()
        .run(context())
        .expect("failed to run the Tauri application");
}

#[test]
fn panel_is_the_only_window() {
    let context = context();
    let windows = &context.config().app.windows;
    assert_eq!(windows.len(), 1);
    assert_eq!(windows[0].label, "panel");
    assert_eq!((windows[0].width, windows[0].height), (377.0, 610.0));
    assert_eq!(context.config().identifier, "app.git-review-notifier");
}
