use crate::{
    ipc::dto::SettingsPageDto,
    shell::ShellActions,
    tray::{PanelClick, TRAY_ID},
};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use tauri::{
    AppHandle, LogicalSize, Manager, PhysicalPosition, PhysicalRect, Runtime, WebviewWindow,
    WebviewWindowBuilder, WindowEvent,
};
use tauri_plugin_positioner::{Position, WindowExt};

const PANEL_WIDTH: f64 = 377.;

// The panel starts hidden. Keep transitions independent of native visibility events.
#[derive(Default)]
pub struct PanelOpen(AtomicBool);

// Serialize creation and locale changes, including simultaneous menu and IPC requests.
pub struct SettingsTitle(pub tauri::async_runtime::Mutex<String>);

fn panel<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<WebviewWindow<R>> {
    app.get_webview_window("panel")
        .ok_or(tauri::Error::WindowNotFound)
}

fn is_panel_open<R: Runtime>(app: &AppHandle<R>) -> bool {
    app.state::<PanelOpen>().0.load(Ordering::SeqCst)
}

// Seed the plugin even if a shortcut opens the panel before the first tray event.
fn seed_tray_position<R: Runtime>(app: &AppHandle<R>) {
    let Some(icon) = app.tray_by_id(TRAY_ID) else {
        return;
    };
    let rect = match icon.rect() {
        Ok(Some(rect)) => rect,
        Ok(None) => return,
        Err(error) => {
            eprintln!("Could not read tray position: {error}");
            return;
        }
    };
    tauri_plugin_positioner::on_tray_event(
        app,
        &tauri::tray::TrayIconEvent::Move {
            id: icon.id().clone(),
            position: rect.position.to_physical(1.),
            rect,
        },
    );
}

#[cfg(any(target_os = "macos", test))]
fn below_icon(
    icon: PhysicalRect<f64, u32>,
    scale: f64,
    monitors: impl IntoIterator<Item = (PhysicalRect<i32, u32>, f64)>,
) -> Option<tauri::LogicalPosition<f64>> {
    let origin = icon.position.to_logical::<f64>(scale);
    let size = icon.size.to_logical::<f64>(scale);
    let center = origin.x + size.width / 2.;
    monitors.into_iter().find_map(|(bounds, scale)| {
        let top_left = bounds.position.to_logical::<f64>(scale);
        let width = bounds.size.to_logical::<f64>(scale).width;
        if !(top_left.x..top_left.x + width).contains(&center)
            || (origin.y - top_left.y).abs() > 60.
        {
            return None;
        }
        let right = top_left.x + (width - PANEL_WIDTH).max(0.);
        let left = (center - PANEL_WIDTH / 2.).clamp(top_left.x, right);
        Some(tauri::LogicalPosition::new(left, origin.y + size.height))
    })
}

#[cfg(target_os = "macos")]
fn position_below_icon<R: Runtime>(window: &WebviewWindow<R>) -> tauri::Result<bool> {
    let Some(icon) = window.app_handle().tray_by_id(TRAY_ID) else {
        return Ok(false);
    };
    // Read both values on the main thread before the status item can change screens.
    let geometry = icon.with_inner_tray_icon(|tray| {
        let mtm = objc2::MainThreadMarker::new()?;
        let window = tray.ns_status_item()?.button(mtm)?.window()?;
        let rect = tray.rect()?;
        Some((
            PhysicalRect {
                position: rect.position,
                size: rect.size,
            },
            window.backingScaleFactor(),
        ))
    })?;
    let Some((rect, scale)) = geometry else {
        return Ok(false);
    };
    let monitors = window.available_monitors()?.into_iter().map(|monitor| {
        (
            PhysicalRect {
                position: *monitor.position(),
                size: *monitor.size(),
            },
            monitor.scale_factor(),
        )
    });
    let Some(point) = below_icon(rect, scale, monitors) else {
        return Ok(false);
    };
    window.set_position(point)?;
    Ok(true)
}

fn top_right(area: &PhysicalRect<i32, u32>, scale: f64) -> PhysicalPosition<i32> {
    let width = (PANEL_WIDTH * scale).round() as i32;
    PhysicalPosition::new(
        area.position.x + area.size.width as i32 - width,
        area.position.y,
    )
}

fn position_linux<R: Runtime>(window: &WebviewWindow<R>) -> tauri::Result<()> {
    let monitor = match window.current_monitor()? {
        Some(monitor) => monitor,
        None => window
            .primary_monitor()?
            .ok_or_else(|| std::io::Error::other("No monitor"))?,
    };
    window.set_position(top_right(monitor.work_area(), monitor.scale_factor()))
}

fn position<R: Runtime>(window: &WebviewWindow<R>) {
    #[cfg(target_os = "macos")]
    match position_below_icon(window) {
        Ok(true) => return,
        Ok(false) => {}
        Err(error) => eprintln!("Could not position panel below tray icon: {error}"),
    }
    if cfg!(windows) {
        seed_tray_position(window.app_handle());
        match window.move_window_constrained(Position::TrayCenter) {
            Ok(()) => return,
            Err(error) => eprintln!("Could not position panel above tray icon: {error}"),
        }
    }
    if cfg!(target_os = "linux") {
        if let Err(error) = position_linux(window) {
            eprintln!("Could not position panel at top right: {error}");
        }
    } else if let Err(error) = window.move_window_constrained(Position::TopRight) {
        eprintln!("Could not position panel at top right: {error}");
    }
}

pub fn show_panel<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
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
                eprintln!("Could not focus panel: {error}");
            }
        }) {
            eprintln!("Could not schedule panel focus: {error}");
        }
    });
    Ok(())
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
    if is_panel_open(app) {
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
        WindowEvent::Focused(false) if is_panel_open(app) => {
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
    .build()?
    .set_focus()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_panel_in_points_on_the_status_item_screen() {
        use tauri::LogicalPosition;
        let main = PhysicalRect {
            position: (0, 0).into(),
            size: (3456, 2234).into(),
        };
        let right = PhysicalRect {
            position: (1728, 0).into(),
            size: (1920, 1080).into(),
        };
        let above = PhysicalRect {
            position: (0, -1056).into(),
            size: (1920, 1056).into(),
        };
        let monitors = [(main, 2.), (right, 1.), (above, 1.)];
        let point = |x, y, scale| {
            let icon = PhysicalRect {
                position: (x, y).into(),
                size: (40, 24).into(),
            };
            below_icon(icon, scale, monitors)
        };
        assert_eq!(
            point(3000., 0., 1.),
            Some(LogicalPosition::new(2831.5, 24.))
        );
        assert_eq!(
            point(3000., 0., 2.),
            Some(LogicalPosition::new(1321.5, 12.))
        );
        assert_eq!(point(3416., 0., 2.), Some(LogicalPosition::new(1351., 12.)));
        assert_eq!(
            point(800., -1056., 1.),
            Some(LogicalPosition::new(631.5, -1032.))
        );
        assert_eq!(point(800., -500., 1.), None);
        assert_eq!(point(4000., 0., 1.), None);
    }

    #[test]
    fn top_right_uses_the_scaled_panel_width_before_first_configure() {
        let area = PhysicalRect {
            position: (-1920, 48).into(),
            size: (1920, 1032).into(),
        };
        assert_eq!(top_right(&area, 2.), PhysicalPosition::new(-754, 48));
    }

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
