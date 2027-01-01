use super::icons;
use notify_rust::NotificationResponse;
use pr_nudger_application::ports::Notifier;
use pr_nudger_domain::{
    language::Locale,
    notification::{Notification, NotificationTarget},
};
use pr_nudger_infrastructure::{messages::Messages, notifier::text, os::Os};
use std::{path::PathBuf, sync::Arc, thread};
use tauri::Manager;
use tokio::sync::mpsc::Sender;

#[derive(Debug, PartialEq, Eq)]
struct BannerStyle {
    sound: Option<&'static str>,
    app_icon: bool,
    default_action: bool,
}

fn banner_style(os: Os) -> BannerStyle {
    BannerStyle {
        sound: match os {
            Os::MacOs => Some("NSUserNotificationDefaultSoundName"),
            Os::Windows => Some("Default"),
            Os::Linux => None,
        },
        app_icon: os == Os::Linux,
        default_action: os == Os::Linux,
    }
}

fn banner(summary: &str, body: &str, style: &BannerStyle) -> notify_rust::Notification {
    let mut banner = notify_rust::Notification::new();
    banner.summary(summary).body(body);
    if let Some(sound) = style.sound {
        banner.sound_name(sound);
    }
    if style.app_icon {
        banner.auto_icon();
    }
    if style.default_action {
        banner.action("default", "");
    }
    banner
}

pub struct OsNotifier {
    messages: Arc<Messages>,
    clicks: Sender<NotificationTarget>,
    style: BannerStyle,
    icon_dir: Option<PathBuf>,
    #[cfg(windows)]
    app_id: String,
}

impl OsNotifier {
    pub fn new(
        app: tauri::AppHandle,
        messages: Arc<Messages>,
        clicks: Sender<NotificationTarget>,
        os: Os,
    ) -> Self {
        // Set the identity before the first send to avoid the AppleScript lookup.
        #[cfg(target_os = "macos")]
        if let Err(error) = notify_rust::set_application(if tauri::is_dev() {
            "com.apple.Terminal"
        } else {
            &app.config().identifier
        }) {
            tracing::warn!(%error, "Failed to set notification identity");
        }

        let icon_dir = match app.path().app_cache_dir() {
            Ok(cache) => {
                let dir = cache.join("notifications");
                icons::write_all(&dir);
                Some(dir)
            }
            Err(error) => {
                tracing::warn!(%error, "Failed to locate app cache directory");
                None
            }
        };

        Self {
            messages,
            clicks,
            style: banner_style(os),
            icon_dir,
            #[cfg(windows)]
            app_id: app.config().identifier.clone(),
        }
    }
}

#[async_trait::async_trait]
impl Notifier for OsNotifier {
    async fn send(&self, notification: &Notification, locale: &Locale) {
        let (summary, body) = text::render(notification.content(), locale, &self.messages);
        let mut banner = banner(&summary, &body, &self.style);
        let icon = notification.icon();
        let image = self
            .icon_dir
            .as_ref()
            .and_then(|dir| icons::ensure(dir, icon));
        if let Some(path) = image.as_ref().and_then(|path| path.to_str()) {
            banner.image_path(path);
        }
        #[cfg(windows)]
        if !tauri::is_dev() {
            banner.app_id(&self.app_id);
        }

        let clicks = self.clicks.clone();
        let target = notification.target().clone();
        if let Err(error) = thread::Builder::new().spawn(move || {
            #[cfg(all(unix, not(target_os = "macos")))]
            match notify_rust::get_capabilities() {
                Ok(capabilities) if capabilities.iter().any(|cap| cap == "body-markup") => {
                    banner.body = text::escape_markup(&banner.body);
                }
                Ok(_) => {}
                Err(error) => {
                    tracing::warn!(?icon, %error, "Failed to query notification capabilities")
                }
            }

            let handle = match banner.show() {
                Ok(handle) => handle,
                Err(error) => {
                    tracing::warn!(?icon, %error, "Failed to show notification");
                    return;
                }
            };
            if let Err(error) = handle.wait_for_response(move |response: &NotificationResponse| {
                if matches!(
                    response,
                    NotificationResponse::Default | NotificationResponse::Action(_)
                ) && clicks.blocking_send(target).is_err()
                {
                    tracing::warn!(?icon, "Notification click channel closed");
                }
            }) {
                tracing::warn!(?icon, %error, "Failed to wait for notification response");
            }
        }) {
            tracing::warn!(?icon, %error, "Failed to spawn notification thread");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banner_style_per_os() {
        for os in [Os::MacOs, Os::Windows, Os::Linux] {
            let expected = match os {
                Os::MacOs => BannerStyle {
                    sound: Some("NSUserNotificationDefaultSoundName"),
                    app_icon: false,
                    default_action: false,
                },
                Os::Windows => BannerStyle {
                    sound: Some("Default"),
                    app_icon: false,
                    default_action: false,
                },
                Os::Linux => BannerStyle {
                    sound: None,
                    app_icon: true,
                    default_action: true,
                },
            };
            let style = banner_style(os);
            assert_eq!(style, expected, "{os:?}");
            let banner = banner("summary", "a < b & c", &style);
            assert_eq!(
                (banner.summary.as_str(), banner.body.as_str()),
                ("summary", "a < b & c")
            );
        }
    }
}
