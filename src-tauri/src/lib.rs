//! Rust side of the presentation layer and the composition root.
//! Presentation may use Tauri and the application layer. The composition root
//! may also depend on the domain and infrastructure layers.

mod ipc;
mod shell;
mod tray;
mod windows;

use grn_domain::language::Locale;
use grn_infrastructure::messages::Messages;
use shell::ShellActions;
use std::sync::Arc;
use tauri::Manager;

struct Stub(tauri::AppHandle);

impl ShellActions for Stub {
    fn panel_opened(&self) {
        eprintln!("panel_opened");
    }
    fn panel_closed(&self) {
        eprintln!("panel_closed");
    }
    fn refresh(&self) {
        eprintln!("refresh");
    }
    fn quit(&self) {
        eprintln!("quit");
        self.0.exit(0);
    }
}

fn context() -> tauri::Context<tauri::Wry> {
    tauri::generate_context!()
}

pub fn run() {
    ipc::commands::register(tauri::Builder::default())
        .plugin(tauri_plugin_positioner::init())
        .manage(windows::PanelOpen::default())
        .on_window_event(windows::on_event)
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            let messages = Messages::load();
            let locale = Locale::new("en", &messages.shipped()).expect("English catalog");
            app.manage(Arc::new(Stub(app.handle().clone())) as Arc<dyn ShellActions>);
            tray::install(app.handle(), &messages, &locale)?;
            Ok(())
        })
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
    assert!(!windows[0].decorations);
    assert!(!windows[0].resizable);
    assert!(!windows[0].minimizable);
    assert!(windows[0].transparent);
    assert!(!windows[0].visible);
    assert!(windows[0].skip_taskbar);
    assert!(windows[0].always_on_top);
    assert_eq!(context.config().identifier, "app.git-review-notifier");
}
