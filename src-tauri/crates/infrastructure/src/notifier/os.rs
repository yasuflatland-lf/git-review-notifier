use super::text::render;
use crate::messages::Messages;
use grn_application::ports::Notifier;
use grn_domain::{
    language::Locale,
    notification::{Notification, NotificationIcon, NotificationTarget},
};
use notify_rust::NotificationResponse;
use std::{fs, path::PathBuf, sync::Arc, thread};
use tauri::Manager;
use tokio::sync::mpsc::Sender;

pub struct OsNotifier {
    messages: Arc<Messages>,
    clicks: Sender<NotificationTarget>,
    icons: Vec<(NotificationIcon, PathBuf)>,
    #[cfg(windows)]
    app_id: String,
}

impl OsNotifier {
    pub fn new(
        app: tauri::AppHandle,
        messages: Arc<Messages>,
        clicks: Sender<NotificationTarget>,
    ) -> Self {
        #[cfg(target_os = "macos")]
        {
            // Set the identity before the first send to avoid the AppleScript lookup.
            let _ = notify_rust::set_application(if tauri::is_dev() {
                "com.apple.Terminal"
            } else {
                &app.config().identifier
            });
        }

        let mut icons = Vec::new();
        if let Ok(cache) = app.path().app_cache_dir() {
            let dir = cache.join("notifications");
            if fs::create_dir_all(&dir).is_ok() {
                let mut write = |icon, name: &str, bytes: &[u8]| {
                    let path = dir.join(name);
                    if fs::write(&path, bytes).is_ok() {
                        icons.push((icon, path));
                    }
                };
                write(
                    NotificationIcon::Approved,
                    "approved.png",
                    include_bytes!("../../../../icons/notifications/approved.png"),
                );
                write(
                    NotificationIcon::Mergeable,
                    "mergeable.png",
                    include_bytes!("../../../../icons/notifications/mergeable.png"),
                );
                write(
                    NotificationIcon::Reply,
                    "reply.png",
                    include_bytes!("../../../../icons/notifications/reply.png"),
                );
                write(
                    NotificationIcon::PullRequest,
                    "pull-request.png",
                    include_bytes!("../../../../icons/notifications/pull-request.png"),
                );
            }
        }
        Self {
            messages,
            clicks,
            icons,
            #[cfg(windows)]
            app_id: app.config().identifier.clone(),
        }
    }
}

#[async_trait::async_trait]
impl Notifier for OsNotifier {
    async fn send(&self, notification: &Notification, locale: &Locale) {
        let (summary, body) = render(notification, locale, &self.messages);
        let mut banner = notify_rust::Notification::new();
        banner.summary(&summary).body(&body);
        if let Some(path) = self
            .icons
            .iter()
            .find(|(icon, _)| *icon == notification.icon())
            .and_then(|(_, path)| path.to_str())
        {
            banner.image_path(path);
        }
        #[cfg(target_os = "linux")]
        banner.action("default", "");
        #[cfg(windows)]
        if !tauri::is_dev() {
            banner.app_id(&self.app_id);
        }

        let clicks = self.clicks.clone();
        let target = notification.target().clone();
        let _ = thread::Builder::new().spawn(move || {
            let Ok(handle) = banner.show() else { return };
            let _ = handle.wait_for_response(move |response: &NotificationResponse| {
                if matches!(
                    response,
                    NotificationResponse::Default | NotificationResponse::Action(_)
                ) {
                    let _ = clicks.blocking_send(target);
                }
            });
        });
    }
}
