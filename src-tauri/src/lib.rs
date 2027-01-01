//! Application startup and composition root.

#![deny(clippy::print_stdout, clippy::print_stderr)]

mod compose;

fn context() -> tauri::Context<tauri::Wry> {
    tauri::generate_context!()
}

pub fn run() {
    tracing_subscriber::fmt::init();
    pr_nudger_shell::ipc::commands::register(tauri::Builder::default())
        .plugin(
            tauri_plugin_opener::Builder::new()
                .open_js_links_on_click(false)
                .build(),
        )
        .plugin(tauri_plugin_positioner::init())
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(pr_nudger_shell::panel_window::PanelOpen::default())
        .on_window_event(pr_nudger_shell::panel_window::on_event)
        .setup(compose::setup)
        .run(context())
        .expect("failed to run the Tauri application");
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    #[test]
    fn screens_run_under_the_documented_policy() {
        let config: Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        assert_eq!(
            config["app"]["security"],
            json!({
                "csp": {
                    "default-src": "'self'",
                    "script-src": "'self'",
                    "style-src": "'self' 'unsafe-inline'",
                    "img-src": "'self' https://avatars.githubusercontent.com",
                    "connect-src": "ipc: http://ipc.localhost",
                    "object-src": "'none'",
                    "base-uri": "'none'",
                    "form-action": "'none'"
                },
                "devCsp": {
                    "default-src": "'self'",
                    "script-src": "'self' 'unsafe-inline'",
                    "style-src": "'self' 'unsafe-inline'",
                    "img-src": "'self' https://avatars.githubusercontent.com",
                    "connect-src": "'self' ipc: http://ipc.localhost ws://localhost:1420",
                    "object-src": "'none'",
                    "base-uri": "'none'",
                    "form-action": "'none'"
                }
            })
        );
    }

    #[test]
    fn screens_may_only_listen_for_events() {
        let capability: Value =
            serde_json::from_str(include_str!("../capabilities/default.json")).unwrap();
        assert_eq!(
            capability["permissions"],
            json!(["core:event:allow-listen", "core:event:allow-unlisten"])
        );
        assert_eq!(
            capability["windows"],
            json!([
                pr_nudger_shell::panel_window::LABEL,
                pr_nudger_shell::settings_window::LABEL
            ])
        );
    }

    #[test]
    fn only_the_macos_settings_window_may_drag_and_zoom() {
        let capability: Value =
            serde_json::from_str(include_str!("../capabilities/settings-macos.json")).unwrap();
        assert_eq!(capability["platforms"], json!(["macOS"]));
        assert_eq!(
            capability["windows"],
            json!([pr_nudger_shell::settings_window::LABEL])
        );
        assert_eq!(
            capability["permissions"],
            json!([
                "core:window:allow-start-dragging",
                "core:window:allow-internal-toggle-maximize"
            ])
        );
    }
}
