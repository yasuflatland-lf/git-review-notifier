use crate::{
    panel_position::position,
    panel_size::{PANEL_WIDTH, panel_height},
    shell::ShellActions,
    tray::click::PanelClick,
};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use tauri::{AppHandle, LogicalSize, Manager, Runtime, WebviewWindow, WindowEvent};

pub(crate) const LABEL: &str = "panel";

// The panel starts hidden. Keep transitions independent of native visibility events.
#[derive(Default)]
pub(crate) struct PanelOpen(AtomicBool);

fn panel<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<WebviewWindow<R>> {
    app.get_webview_window(LABEL)
        .ok_or(tauri::Error::WindowNotFound)
}

fn is_panel_open<R: Runtime>(app: &AppHandle<R>) -> bool {
    app.state::<PanelOpen>().0.load(Ordering::SeqCst)
}

pub(crate) fn show_panel<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let window = panel(app)?;
    window.unminimize()?;
    position(&window);
    window.show()?;
    if !app.state::<PanelOpen>().0.swap(true, Ordering::SeqCst) {
        app.state::<Arc<dyn ShellActions>>().panel_opened();
    }
    if !cfg!(target_os = "linux") {
        return window.set_focus();
    }
    // Queue focus behind GTK's show. Dispatching from the main thread runs inline.
    tauri::async_runtime::spawn(async move {
        let panel = window.clone();
        if let Err(error) = window.run_on_main_thread(move || {
            if let Err(error) = panel.set_focus() {
                tracing::warn!(%error, "Could not focus panel");
            }
        }) {
            tracing::warn!(%error, "Could not schedule panel focus");
        }
    });
    Ok(())
}

pub(crate) fn hide_panel<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let open = app.state::<PanelOpen>();
    // Hiding can itself deliver a focus loss.
    if open.0.swap(false, Ordering::SeqCst) {
        if let Err(error) = panel(app).and_then(|window| window.hide()) {
            open.0.store(true, Ordering::SeqCst);
            return Err(error);
        }
        app.state::<Arc<dyn ShellActions>>().panel_closed();
    }
    Ok(())
}

pub(crate) fn toggle_panel<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    if is_panel_open(app) {
        hide_panel(app)
    } else {
        show_panel(app)
    }
}

pub(crate) fn on_event<R: Runtime>(window: &tauri::Window<R>, event: &WindowEvent) {
    if window.label() != LABEL {
        return;
    }
    let app = window.app_handle();
    match event {
        WindowEvent::CloseRequested { api, .. } => api.prevent_close(),
        WindowEvent::Focused(false) if is_panel_open(app) => {
            app.state::<PanelClick>().blurred();
        }
        _ => return,
    }
    if let Err(error) = hide_panel(app) {
        tracing::warn!(%error, "Could not hide panel");
    }
}

pub(crate) fn resize_panel<R: Runtime>(app: &AppHandle<R>, height: f64) -> tauri::Result<()> {
    let window = panel(app)?;
    let size = LogicalSize::new(PANEL_WIDTH, panel_height(height)?);
    if cfg!(target_os = "linux") {
        // GTK ignores size changes on non-resizable windows.
        window.set_resizable(true)?;
        window.set_min_size(Some(size))?;
        window.set_max_size(Some(size))?;
    }
    window.set_size(size)?;
    if is_panel_open(app) {
        position(&window);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tauri::WebviewWindowBuilder;

    #[test]
    fn repeated_requests_and_blur_pair_panel_callbacks() {
        use tauri::test;
        #[derive(Default)]
        struct Recorder(std::sync::Mutex<Vec<bool>>);
        impl ShellActions for Recorder {
            fn panel_opened(&self) {
                self.0.lock().unwrap().push(true);
            }
            fn panel_closed(&self) {
                self.0.lock().unwrap().push(false);
            }
            fn refresh(&self) {
                unreachable!()
            }
            fn quit(&self) {
                unreachable!()
            }
        }
        let calls = Arc::new(Recorder::default());
        let app = test::mock_builder()
            .plugin(tauri_plugin_positioner::init())
            .manage(PanelOpen::default())
            .manage(PanelClick::default())
            .manage(calls.clone() as Arc<dyn ShellActions>)
            .build(test::mock_context(test::noop_assets()))
            .unwrap();
        let panel = WebviewWindowBuilder::new(&app, LABEL, Default::default())
            .visible(false)
            .build()
            .unwrap();
        let app = app.handle();
        hide_panel(app).unwrap();
        show_panel(app).unwrap();
        show_panel(app).unwrap();
        resize_panel(app, 200.).unwrap();
        on_event(&panel.as_ref().window(), &WindowEvent::Focused(false));
        hide_panel(app).unwrap();
        toggle_panel(app).unwrap();
        toggle_panel(app).unwrap();
        assert_eq!(*calls.0.lock().unwrap(), [true, false, true, false]);
    }
}
