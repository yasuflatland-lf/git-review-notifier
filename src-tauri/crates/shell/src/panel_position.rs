use crate::{panel_size::PANEL_WIDTH, tray::TRAY_ID};
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalRect, Runtime, WebviewWindow};
use tauri_plugin_positioner::{Position, WindowExt};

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

pub(crate) fn position<R: Runtime>(window: &WebviewWindow<R>) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::{collection::vec, prelude::*, sample::select};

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
    }

    #[test]
    fn top_right_uses_the_scaled_panel_width_before_first_configure() {
        let area = PhysicalRect {
            position: (-1920, 48).into(),
            size: (1920, 1032).into(),
        };
        assert_eq!(top_right(&area, 2.), PhysicalPosition::new(-754, 48));
    }
}
