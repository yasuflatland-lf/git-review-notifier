use super::appearance::appearance;
use super::image;
use async_trait::async_trait;
use pr_nudger_application::{ports::Tray, view_state::TrayState};
use pr_nudger_domain::language::Locale;
use pr_nudger_infrastructure::messages::{MessageArg, Messages};
use pr_nudger_infrastructure::os::Os;
use std::sync::Arc;
use tauri::image::Image;

pub struct TauriTray {
    app: tauri::AppHandle,
    id: &'static str,
    messages: Arc<Messages>,
    os: Os,
}

impl TauriTray {
    pub fn new(app: tauri::AppHandle, id: &'static str, messages: Arc<Messages>, os: Os) -> Self {
        Self {
            app,
            id,
            messages,
            os,
        }
    }
}

#[async_trait]
impl Tray for TauriTray {
    async fn show(&self, state: &TrayState, locale: &Locale) {
        let Some(mut icon) = self.app.tray_by_id(self.id) else {
            tracing::warn!("Missing main tray icon");
            return;
        };
        show(&mut icon, state, self.os, &self.messages, locale);
    }
}

trait TrayIcon {
    fn set_icon(&mut self, image: Image<'static>) -> tauri::Result<()>;
    fn set_icon_templated(&mut self, image: Image<'static>) -> tauri::Result<()>;
    fn set_title(&mut self, title: Option<String>) -> tauri::Result<()>;
    fn set_tooltip(&mut self, tooltip: Option<String>) -> tauri::Result<()>;
}

impl TrayIcon for tauri::tray::TrayIcon {
    fn set_icon(&mut self, image: Image<'static>) -> tauri::Result<()> {
        tauri::tray::TrayIcon::set_icon(self, Some(image))
    }

    fn set_icon_templated(&mut self, image: Image<'static>) -> tauri::Result<()> {
        tauri::tray::TrayIcon::set_icon_templated(self, Some(image))
    }

    fn set_title(&mut self, title: Option<String>) -> tauri::Result<()> {
        tauri::tray::TrayIcon::set_title(self, title)
    }

    fn set_tooltip(&mut self, tooltip: Option<String>) -> tauri::Result<()> {
        tauri::tray::TrayIcon::set_tooltip(self, tooltip)
    }
}

fn show(icon: &mut impl TrayIcon, state: &TrayState, os: Os, messages: &Messages, locale: &Locale) {
    let appearance = appearance(state, os);
    let tooltip = appearance.tooltip.map(|(key, count)| {
        messages.text(locale, key, &[("count", MessageArg::Number(count.into()))])
    });
    let update = image(&appearance.image, os).and_then(|image| match os {
        Os::MacOs => icon.set_icon_templated(image),
        Os::Windows | Os::Linux => icon.set_icon(image),
    });
    for (part, result) in [
        ("image", update),
        ("title", icon.set_title(appearance.title)),
        ("tooltip", icon.set_tooltip(tooltip)),
    ] {
        if let Err(error) = result {
            tracing::warn!(%error, part, "Could not update tray");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pr_nudger_domain::attention::BadgeCount;

    #[derive(Default)]
    struct FakeIcon {
        titles: Vec<Option<String>>,
        templated: Vec<bool>,
    }

    impl TrayIcon for FakeIcon {
        fn set_icon(&mut self, _: Image<'static>) -> tauri::Result<()> {
            self.templated.push(false);
            Ok(())
        }

        fn set_icon_templated(&mut self, _: Image<'static>) -> tauri::Result<()> {
            self.templated.push(true);
            Ok(())
        }

        fn set_title(&mut self, title: Option<String>) -> tauri::Result<()> {
            self.titles.push(title);
            Ok(())
        }

        fn set_tooltip(&mut self, _: Option<String>) -> tauri::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn macos_badge_and_linux_zero_count_clear_the_previous_title() {
        let messages = Messages::load();
        let locale = Locale::new("en", &messages.shipped()).unwrap();
        for (os, states) in [
            (Os::MacOs, [(5, false), (5, true)]),
            (Os::Linux, [(5, false), (0, false)]),
        ] {
            let mut icon = FakeIcon::default();
            for (count, new_activity) in states {
                let state = TrayState {
                    badge: BadgeCount::new(count),
                    new_activity,
                    cannot_fetch: false,
                };
                show(&mut icon, &state, os, &messages, &locale);
            }
            assert_eq!(icon.titles, [Some("5".into()), None], "{os:?}");
        }
    }

    #[test]
    fn every_macos_update_and_no_other_uses_a_template_image() {
        let messages = Messages::load();
        let locale = Locale::new("en", &messages.shipped()).unwrap();
        for (os, templated) in [(Os::MacOs, true), (Os::Windows, false), (Os::Linux, false)] {
            let mut icon = FakeIcon::default();
            // Plain, badge, plain again after the panel closes, cannot fetch.
            for (count, new_activity, cannot_fetch) in [
                (0, false, false),
                (5, true, false),
                (5, false, false),
                (5, false, true),
            ] {
                let state = TrayState {
                    badge: BadgeCount::new(count),
                    new_activity,
                    cannot_fetch,
                };
                show(&mut icon, &state, os, &messages, &locale);
            }
            assert_eq!(icon.templated, [templated; 4], "{os:?}");
        }
    }
}
