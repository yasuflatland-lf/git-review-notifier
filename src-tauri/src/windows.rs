use crate::{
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
const PANEL_MIN_HEIGHT: f64 = 55.;
const PANEL_MAX_HEIGHT: f64 = 610.;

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
            tracing::warn!(%error, "Could not read tray position");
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
        Err(error) => tracing::warn!(%error, "Could not position panel below tray icon"),
    }
    if cfg!(windows) {
        seed_tray_position(window.app_handle());
        match window.move_window_constrained(Position::TrayCenter) {
            Ok(()) => return,
            Err(error) => tracing::warn!(%error, "Could not position panel above tray icon"),
        }
    }
    if cfg!(target_os = "linux") {
        if let Err(error) = position_linux(window) {
            tracing::warn!(%error, "Could not position panel at top right");
        }
    } else if let Err(error) = window.move_window_constrained(Position::TopRight) {
        tracing::warn!(%error, "Could not position panel at top right");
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
                tracing::warn!(%error, "Could not focus panel");
            }
        }) {
            tracing::warn!(%error, "Could not schedule panel focus");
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
        tracing::warn!(%error, "Could not hide panel");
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
    Ok(height.clamp(PANEL_MIN_HEIGHT, PANEL_MAX_HEIGHT))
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

pub async fn open_settings<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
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
        tauri::WebviewUrl::App("index.html?window=settings".into()),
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
    use proptest::{collection::vec, prelude::*, sample::select};

    #[test]
    fn panel_size_matches_the_window_configuration_and_the_theme() {
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let panel = config["app"]["windows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|window| window["label"] == "panel")
            .expect("missing panel window");
        assert_eq!(panel["width"].as_f64(), Some(PANEL_WIDTH));
        assert_eq!(panel["height"].as_f64(), Some(PANEL_MAX_HEIGHT));

        let theme = include_str!("../../src/tokens/theme.css");
        assert!(theme.contains(&format!("--width-panel: {PANEL_WIDTH}px;")));
        assert!(theme.contains(&format!("--max-height-panel: {PANEL_MAX_HEIGHT}px;")));
    }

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
    fn aligns_the_panel_with_the_right_edge_when_icon_and_monitor_scales_differ() {
        let icon = PhysicalRect {
            position: (1416.6358333333333, -2558.3333333333335).into(),
            size: (64, 21).into(),
        };
        let monitor = PhysicalRect {
            position: (-896, -2980).into(),
            size: (2637, 691).into(),
        };
        let left = monitor.position.to_logical::<f64>(1.5).x;
        let width = monitor.size.to_logical::<f64>(1.5).width;
        let top = icon.position.to_logical::<f64>(1.25).y;
        let height = icon.size.to_logical::<f64>(1.25).height;
        let expected = tauri::LogicalPosition::new(left + (width - 377.), top + height);
        assert_eq!(below_icon(icon, 1.25, [(monitor, 1.5)]), Some(expected));
    }

    type Monitor = (PhysicalRect<i32, u32>, f64);
    type Icon = (PhysicalRect<f64, u32>, f64);

    fn scale() -> impl Strategy<Value = f64> {
        select(vec![1., 1.25, 1.5, 2.])
    }

    fn monitor() -> impl Strategy<Value = Monitor> {
        let position = (-4000..=4000, -4000..=4000);
        let size = (300..=4000u32, 300..=3000u32);
        (position, size, scale()).prop_map(|(position, size, scale)| {
            let bounds = PhysicalRect {
                position: position.into(),
                size: size.into(),
            };
            (bounds, scale)
        })
    }

    fn placement() -> impl Strategy<Value = (Icon, Vec<Monitor>)> {
        let size = (16..=64u32, 16..=64u32);
        (vec(monitor(), 1..=3), size, scale()).prop_flat_map(|(monitors, size, scale)| {
            let fraction = prop_oneof![0.0f64..=1.0, select(vec![0., 0.001, 0.5, 0.999, 1.])];
            let offset = select(vec![-61.0f64, -60., -59., 0., 59., 60., 61.]);
            let near = (select(monitors.clone()), fraction, offset).prop_map(
                move |((bounds, factor), fraction, offset)| {
                    let origin = bounds.position.to_logical::<f64>(factor);
                    let width = bounds.size.to_logical::<f64>(factor).width;
                    let x = (origin.x + fraction * width) * scale - f64::from(size.0) / 2.;
                    let y = (origin.y + offset) * scale;
                    (x.clamp(-4000., 8000.), y.clamp(-4000., 8000.))
                },
            );
            let position = prop_oneof![
                1 => (-4000.0..=8000.0, -4000.0..=8000.0),
                4 => near,
            ];
            let icon = position.prop_map(move |position| {
                let rect = PhysicalRect {
                    position: position.into(),
                    size: size.into(),
                };
                (rect, scale)
            });
            (icon, Just(monitors))
        })
    }

    proptest! {
        #![proptest_config(ProptestConfig {
            cases: 256,
            failure_persistence: None,
            ..ProptestConfig::default()
        })]

        #[test]
        fn the_panel_goes_below_the_icon_on_the_icon_s_monitor(
            ((icon, scale), monitors) in placement(),
        ) {
            let origin = icon.position.to_logical::<f64>(scale);
            let size = icon.size.to_logical::<f64>(scale);
            let center = origin.x + size.width / 2.;
            let first = monitors.iter().find_map(|(bounds, factor)| {
                let corner = bounds.position.to_logical::<f64>(*factor);
                let width = bounds.size.to_logical::<f64>(*factor).width;
                let inside = corner.x <= center && center < corner.x + width;
                (inside && (origin.y - corner.y).abs() <= 60.).then_some((corner.x, width))
            });

            let result = below_icon(icon, scale, monitors);
            if let Some((left, width)) = first {
                prop_assert!(result.is_some());
                let point = result.unwrap();
                prop_assert_eq!(point.y, origin.y + size.height);
                let right = left + width;
                // Adding left first can round the upper bound down by one ulp.
                prop_assert!(left <= point.x && point.x <= left.max(left + (width - 377.)));
                if width >= 377. && center - left >= 188.5 && right - center >= 188.5 {
                    prop_assert_eq!(point.x, center - 188.5);
                }
            } else {
                prop_assert_eq!(result, None);
            }
        }

        #[test]
        fn panel_height_stays_within_the_limits(input in prop_oneof![
            proptest::num::f64::ANY.prop_filter("finite", |x| x.is_finite()),
            54.0..=611.0,
            select(vec![54., 55., 56., 609., 610., 611.]),
        ]) {
            let height = panel_height(input).unwrap();
            prop_assert!((55.0..=610.0).contains(&height));
            if (55.0..=610.0).contains(&input) {
                prop_assert_eq!(height, input);
            }
            for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                prop_assert!(panel_height(invalid).is_err());
            }
        }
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
