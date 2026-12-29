use super::{Calls, Script};
use crate::{
    errors::{ShortcutError, SystemError},
    ports::{
        Browser, Clock, LoginItem, Notifier, PanelShortcut, ScreenEvents, SystemLanguages, Tray,
    },
    view_state::{PanelState, SettingsState, TrayState},
};
use async_trait::async_trait;
use grn_domain::{
    language::Locale, notification::Notification, open_target::OpenTarget, settings::Shortcut,
    time::Timestamp,
};
use std::{sync::Mutex, time::Duration};

#[derive(Default)]
pub struct FakeNotifier {
    pub calls: Calls<(Notification, Locale)>,
}

#[async_trait]
impl Notifier for FakeNotifier {
    async fn send(&self, notification: &Notification, locale: &Locale) {
        self.calls.record((notification.clone(), locale.clone()));
    }
}

#[derive(Default)]
pub struct FakeTray {
    pub calls: Calls<(TrayState, Locale)>,
}

#[async_trait]
impl Tray for FakeTray {
    async fn show(&self, state: &TrayState, locale: &Locale) {
        self.calls.record((state.clone(), locale.clone()));
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScreenEventsCall {
    PanelChanged(PanelState),
    SettingsChanged(SettingsState),
}

#[derive(Default)]
pub struct FakeScreenEvents {
    pub calls: Calls<ScreenEventsCall>,
}

#[async_trait]
impl ScreenEvents for FakeScreenEvents {
    async fn panel_changed(&self, state: &PanelState) {
        self.calls
            .record(ScreenEventsCall::PanelChanged(state.clone()));
    }

    async fn settings_changed(&self, state: &SettingsState) {
        self.calls
            .record(ScreenEventsCall::SettingsChanged(state.clone()));
    }
}

#[derive(Default)]
pub struct FakeBrowser {
    pub calls: Calls<OpenTarget>,
}

#[async_trait]
impl Browser for FakeBrowser {
    async fn open(&self, target: &OpenTarget) {
        self.calls.record(target.clone());
    }
}

#[derive(Default)]
pub struct FakeSystemLanguages {
    pub calls: Calls<()>,
    languages: Mutex<Vec<String>>,
}

impl FakeSystemLanguages {
    pub fn set(&self, languages: Vec<String>) {
        *self.languages.lock().unwrap() = languages;
    }
}

#[async_trait]
impl SystemLanguages for FakeSystemLanguages {
    async fn preferred(&self) -> Vec<String> {
        self.calls.record(());
        self.languages.lock().unwrap().clone()
    }
}

#[derive(Default)]
pub struct FakeLoginItem {
    pub calls: Calls<bool>,
    pub set_enabled: Script<Result<(), SystemError>>,
}

#[async_trait]
impl LoginItem for FakeLoginItem {
    async fn set_enabled(&self, enabled: bool) -> Result<(), SystemError> {
        self.calls.record(enabled);
        self.set_enabled.next().unwrap_or(Ok(()))
    }
}

#[derive(Default)]
pub struct FakePanelShortcut {
    pub calls: Calls<Option<Shortcut>>,
    pub register: Script<Result<(), ShortcutError>>,
}

#[async_trait]
impl PanelShortcut for FakePanelShortcut {
    async fn register(&self, shortcut: Option<&Shortcut>) -> Result<(), ShortcutError> {
        self.calls.record(shortcut.cloned());
        self.register.next().unwrap_or(Ok(()))
    }
}

pub struct FixedClock {
    time: Mutex<Timestamp>,
    pub calls: Calls<()>,
}

impl Default for FixedClock {
    fn default() -> Self {
        Self::new(Timestamp::new(0))
    }
}

impl FixedClock {
    pub fn new(time: Timestamp) -> Self {
        Self {
            time: Mutex::new(time),
            calls: Calls::default(),
        }
    }

    pub fn set(&self, time: Timestamp) {
        *self.time.lock().unwrap() = time;
    }

    pub fn advance(&self, duration: Duration) {
        let mut time = self.time.lock().unwrap();
        let millis = i64::try_from(duration.as_millis()).unwrap();
        *time = Timestamp::new(time.millis().checked_add(millis).unwrap());
    }
}

impl Clock for FixedClock {
    fn now(&self) -> Timestamp {
        self.calls.record(());
        *self.time.lock().unwrap()
    }
}
