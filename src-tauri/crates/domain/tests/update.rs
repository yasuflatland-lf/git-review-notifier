use crate::strategies;
use grn_domain::{
    error::ValueError,
    notification::{Notification, NotificationContent, NotificationIcon, NotificationTarget},
    update::{AppVersion, UpdateState, available, release_page, to_announce},
};
use proptest::prelude::*;

fn version(text: &str) -> AppVersion {
    AppVersion::parse(text).unwrap()
}

#[test]
fn accepts_only_three_plain_decimal_parts() {
    for valid in ["0.3.0", "0.0.0", "18446744073709551615.0.1"] {
        assert_eq!(version(valid).to_string(), valid);
    }
    for invalid in [
        "",
        "v0.3.0",
        "0.3",
        "0.3.0-rc.1",
        "00.3.0",
        "0.03.0",
        "0.3.00",
        " 0.3.0",
        "0.3.0 ",
        "0..0",
        "0.3.",
        "0.3.0.1",
        "0.+3.0",
        "0.3.18446744073709551616",
    ] {
        assert_eq!(
            AppVersion::parse(invalid),
            Err(ValueError::InvalidAppVersion),
            "{invalid:?}"
        );
    }
}

#[test]
fn compares_parts_as_numbers() {
    assert!(version("0.9.9") < version("0.10.0"));
    assert!(version("0.10.0") < version("1.0.0"));
}

proptest! {
    #![proptest_config(strategies::config())]

    #[test]
    fn every_triple_round_trips(parts in any::<(u64, u64, u64)>()) {
        let (major, minor, patch) = parts;
        let text = format!("{major}.{minor}.{patch}");
        prop_assert_eq!(version(&text).to_string(), text);
    }
}

#[test]
fn availability_and_announcement_follow_the_running_and_remembered_versions() {
    let running = version("0.2.0");
    let newer = Some("0.3.0");
    let newest = Some("0.3.1");
    for (latest, announced, logged_in, shown, sent) in [
        (None, None, true, None, None),
        (Some("0.2.0"), None, true, None, None),
        (Some("0.1.9"), None, true, None, None),
        (newer, None, true, newer, newer),
        (newer, None, false, newer, None),
        (newer, newer, true, newer, None),
        (newest, newer, true, newest, newest),
        (newer, newest, true, newer, None),
    ] {
        let state = UpdateState::new(latest.map(version), announced.map(version));
        assert_eq!(available(&running, &state), shown.map(version).as_ref());
        assert_eq!(
            to_announce(&running, &state, logged_in),
            sent.map(version).as_ref()
        );
    }
}

#[test]
fn latest_can_decrease_but_announced_keeps_the_highest_version() {
    let state = UpdateState::default()
        .with_latest(version("0.3.1"))
        .with_announced(version("0.3.1"))
        .with_latest(version("0.3.0"))
        .with_announced(version("0.3.0"));
    assert_eq!(state.latest(), Some(&version("0.3.0")));
    assert_eq!(state.announced(), Some(&version("0.3.1")));
}

#[test]
fn update_notification_opens_the_release_page() {
    let latest = version("0.3.0");
    let target = release_page(&latest);
    assert_eq!(
        target.as_str(),
        "https://github.com/yasuflatland-lf/git-review-notifier/releases/tag/v0.3.0"
    );
    let notice = Notification::update_available(latest.clone());
    assert_eq!(
        notice.content(),
        &NotificationContent::UpdateAvailable(latest)
    );
    assert_eq!(notice.icon(), NotificationIcon::PullRequest);
    assert_eq!(notice.target(), &NotificationTarget::Open(target));
}
