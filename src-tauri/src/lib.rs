//! Rust side of the presentation layer and the composition root.
//! Presentation may use Tauri and the application layer. The composition root
//! may also depend on the domain and infrastructure layers.

mod compose;
mod ipc;
mod login_loop;
mod shell;
mod shell_actions;
mod state;
mod sync_loop;
mod tray;
mod windows;

fn context() -> tauri::Context<tauri::Wry> {
    tauri::generate_context!()
}

pub fn run() {
    tracing_subscriber::fmt::init();
    ipc::commands::register(tauri::Builder::default())
        .plugin(
            tauri_plugin_opener::Builder::new()
                .open_js_links_on_click(false)
                .build(),
        )
        .plugin(tauri_plugin_positioner::init())
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(windows::PanelOpen::default())
        .on_window_event(windows::on_event)
        .setup(compose::setup)
        .run(context())
        .expect("failed to run the Tauri application");
}
