use crate::{ipc::dto::SettingsPageDto, shell::ShellActions, tray::PanelClick};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use tauri::{
    AppHandle, LogicalSize, Manager, Runtime, WebviewWindow, WebviewWindowBuilder, WindowEvent,
};
use tauri_plugin_positioner::{Position, WindowExt};

// The panel starts hidden. Keep transitions independent of native visibility events.
#[derive(Default)]
pub struct PanelOpen(AtomicBool);

// Serialize creation and locale changes, including simultaneous menu and IPC requests.
pub struct SettingsTitle(pub tauri::async_runtime::Mutex<String>);

fn panel<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<WebviewWindow<R>> {
    app.get_webview_window("panel")
        .ok_or(tauri::Error::WindowNotFound)
}

fn position<R: Runtime>(window: &WebviewWindow<R>) {
    let target = if cfg!(target_os = "macos") {
        Position::TrayBottomCenter
    } else if cfg!(windows) {
        Position::TrayCenter
    } else {
        Position::TopRight
    };
    if !cfg!(target_os = "linux") {
        // Seed the plugin even if a shortcut opens the panel before the first tray event.
        let app = window.app_handle();
        if let Some(icon) = app.tray_by_id("main") {
            match icon.rect() {
                Ok(Some(mut rect)) => {
                    let mut position = rect.position.to_physical::<f64>(1.0);
                    // TrayBottomCenter uses the top edge. Tao sets the frame there verbatim.
                    if cfg!(target_os = "macos") {
                        position.y += rect.size.to_physical::<f64>(1.0).height;
                        rect.position = position.into();
                    }
                    tauri_plugin_positioner::on_tray_event(
                        app,
                        &tauri::tray::TrayIconEvent::Move {
                            id: icon.id().clone(),
                            position,
                            rect,
                        },
                    );
                }
                Ok(None) => (),
                Err(error) => eprintln!("Could not read tray position: {error}"),
            }
        }
    }
    if let Err(error) = window.move_window_constrained(target) {
        eprintln!("Could not position panel: {error}");
        if !cfg!(target_os = "linux")
            && let Err(error) = window.move_window_constrained(Position::TopRight)
        {
            eprintln!("Could not position panel at top right: {error}");
        }
    }
}

pub fn show_panel<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let window = panel(app)?;
    position(&window);
    window.show()?;
    if !app.state::<PanelOpen>().0.swap(true, Ordering::SeqCst) {
        app.state::<Arc<dyn ShellActions>>().panel_opened();
    }
    window.set_focus()
}

pub fn hide_panel<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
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

pub fn toggle_panel<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    if app.state::<PanelOpen>().0.load(Ordering::SeqCst) {
        hide_panel(app)
    } else {
        show_panel(app)
    }
}

pub fn on_event<R: Runtime>(window: &tauri::Window<R>, event: &WindowEvent) {
    if window.label() != "panel" {
        return;
    }
    let app = window.app_handle();
    match event {
        WindowEvent::CloseRequested { api, .. } => api.prevent_close(),
        WindowEvent::Focused(false) if app.state::<PanelOpen>().0.load(Ordering::SeqCst) => {
            app.state::<PanelClick>().blurred();
        }
        _ => return,
    }
    if let Err(error) = hide_panel(app) {
        eprintln!("Could not hide panel: {error}");
    }
}

fn panel_height(height: f64) -> tauri::Result<f64> {
    if !height.is_finite() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Non-finite panel height",
        )
        .into());
    }
    Ok(height.clamp(55.0, 610.0))
}

pub fn resize_panel<R: Runtime>(app: &AppHandle<R>, height: f64) -> tauri::Result<()> {
    let window = panel(app)?;
    window.set_size(LogicalSize::new(377.0, panel_height(height)?))?;
    if app.state::<PanelOpen>().0.load(Ordering::SeqCst) {
        position(&window);
    }
    Ok(())
}

fn settings_url(page: Option<SettingsPageDto>) -> String {
    let mut url = String::from("index.html?window=settings");
    if let Some(page) = page {
        url.push_str("&page=");
        url.push_str(match page {
            SettingsPageDto::Grouping => "grouping",
            SettingsPageDto::Muted => "muted",
            SettingsPageDto::Bots => "bots",
            SettingsPageDto::General => "general",
            SettingsPageDto::Account => "account",
        });
    }
    url
}

pub async fn open_settings<R: Runtime>(
    app: &AppHandle<R>,
    page: Option<SettingsPageDto>,
) -> tauri::Result<()> {
    let state = app.state::<SettingsTitle>();
    let title = state.0.lock().await;
    if let Some(window) = app.get_webview_window("settings") {
        window.unminimize()?;
        window.show()?;
        return window.set_focus();
    }
    WebviewWindowBuilder::new(
        app,
        "settings",
        tauri::WebviewUrl::App(settings_url(page).into()),
    )
    .title(title.as_str())
    .inner_size(754., 466.)
    .decorations(true)
    .skip_taskbar(true)
    .build()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds_content_height() {
        for (input, expected) in [
            (-1., 55.),
            (0., 55.),
            (377.5, 377.5),
            (610., 610.),
            (611., 610.),
        ] {
            assert_eq!(panel_height(input).unwrap(), expected);
        }
        for input in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(panel_height(input).is_err());
        }
    }

    #[test]
    fn settings_links() {
        use SettingsPageDto::*;
        assert_eq!(settings_url(None), "index.html?window=settings");
        for (page, name) in [
            (Grouping, "grouping"),
            (Muted, "muted"),
            (Bots, "bots"),
            (General, "general"),
            (Account, "account"),
        ] {
            assert_eq!(
                settings_url(Some(page)),
                format!("index.html?window=settings&page={name}")
            );
        }
    }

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
        let panel = WebviewWindowBuilder::new(&app, "panel", Default::default())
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
