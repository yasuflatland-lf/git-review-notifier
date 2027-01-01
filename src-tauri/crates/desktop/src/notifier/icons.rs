use pr_nudger_domain::notification::NotificationIcon;
use std::{
    fs,
    path::{Path, PathBuf},
};

fn image(icon: NotificationIcon) -> (&'static str, &'static [u8]) {
    match icon {
        NotificationIcon::Approved => (
            "approved.png",
            include_bytes!("../../../../icons/notifications/approved.png"),
        ),
        NotificationIcon::Mergeable => (
            "mergeable.png",
            include_bytes!("../../../../icons/notifications/mergeable.png"),
        ),
        NotificationIcon::Reply => (
            "reply.png",
            include_bytes!("../../../../icons/notifications/reply.png"),
        ),
        NotificationIcon::PullRequest => (
            "pull-request.png",
            include_bytes!("../../../../icons/notifications/pull-request.png"),
        ),
    }
}

pub(super) fn write_all(dir: &Path) {
    for icon in [
        NotificationIcon::Approved,
        NotificationIcon::Mergeable,
        NotificationIcon::Reply,
        NotificationIcon::PullRequest,
    ] {
        let (name, bytes) = image(icon);
        write(dir, icon, &dir.join(name), bytes);
    }
}

pub(super) fn ensure(dir: &Path, icon: NotificationIcon) -> Option<PathBuf> {
    let (name, bytes) = image(icon);
    let path = dir.join(name);
    (path.is_file() || write(dir, icon, &path, bytes)).then_some(path)
}

fn write(dir: &Path, icon: NotificationIcon, path: &Path, bytes: &[u8]) -> bool {
    if let Err(error) = fs::create_dir_all(dir) {
        tracing::warn!(?icon, %error, "Failed to create notification icon directory");
        return false;
    }
    if let Err(error) = fs::write(path, bytes) {
        tracing::warn!(?icon, %error, "Failed to write notification icon");
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retries_after_startup_writes_fail() {
        let dir = std::env::temp_dir().join(format!("pr-nudger-retry-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("approved.png");
        fs::create_dir(&path).unwrap();
        write_all(&dir);
        assert!(ensure(&dir, NotificationIcon::Approved).is_none());
        fs::remove_dir(&path).unwrap();
        assert_eq!(ensure(&dir, NotificationIcon::Approved).unwrap(), path);
        assert!(path.is_file());
        assert!(ensure(&path, NotificationIcon::Reply).is_none());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn restores_missing_icons_and_only_overwrites_at_startup() {
        let dir = std::env::temp_dir().join(format!("pr-nudger-icons-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        write_all(&dir);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 4);
        let icon = NotificationIcon::Reply;
        let path = dir.join("reply.png");
        let bytes = fs::read(&path).unwrap();
        fs::remove_dir_all(&dir).unwrap();

        assert_eq!(ensure(&dir, icon).unwrap(), path);
        assert_eq!(fs::read(&path).unwrap(), bytes);
        fs::write(&path, b"existing").unwrap();
        assert_eq!(ensure(&dir, icon).unwrap(), path);
        assert_eq!(fs::read(&path).unwrap(), b"existing");

        write_all(&dir);
        assert_eq!(fs::read(&path).unwrap(), bytes);
        fs::remove_dir_all(dir).unwrap();
    }
}
