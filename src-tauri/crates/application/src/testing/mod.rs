//! In-memory ports for application and composition tests.
use crate::ports::Ports;
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};

/// Read the arguments in call order with `calls.get()`.
pub struct Calls<T>(Mutex<Vec<T>>);

impl<T> Default for Calls<T> {
    fn default() -> Self {
        Self(Mutex::default())
    }
}

impl<T> Calls<T> {
    fn record(&self, call: T) {
        self.0.lock().unwrap().push(call);
    }

    pub fn get(&self) -> Vec<T>
    where
        T: Clone,
    {
        self.0.lock().unwrap().clone()
    }
}

/// Push results onto the field named after the method. Calls consume them in order.
pub struct Script<T>(Mutex<VecDeque<T>>);

impl<T> Default for Script<T> {
    fn default() -> Self {
        Self(Mutex::default())
    }
}

impl<T> Drop for Script<T> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            return;
        }
        let n = self.0.get_mut().unwrap().len();
        assert!(n == 0, "{n} scripted results were never used");
    }
}

impl<T> Script<T> {
    pub fn push(&self, result: T) {
        self.0.lock().unwrap().push_back(result);
    }

    fn next(&self) -> Option<T> {
        self.0.lock().unwrap().pop_front()
    }
}

mod github;
mod stores;
mod system;
mod update;
pub use github::*;
pub use stores::*;
pub use system::*;
pub use update::*;

#[derive(Default)]
pub struct Doubles {
    pub latest_version_source: Arc<FakeLatestVersionSource>,
    pub update_store: Arc<FakeUpdateStore>,
    pub pull_request_source: Arc<FakePullRequestSource>,
    pub authentication: Arc<FakeAuthentication>,
    pub credential_store: Arc<FakeCredentialStore>,
    pub snapshot_store: Arc<FakeSnapshotStore>,
    pub settings_store: Arc<FakeSettingsStore>,
    pub notifier: Arc<FakeNotifier>,
    pub tray: Arc<FakeTray>,
    pub screen_events: Arc<FakeScreenEvents>,
    pub browser: Arc<FakeBrowser>,
    pub system_languages: Arc<FakeSystemLanguages>,
    pub login_item: Arc<FakeLoginItem>,
    pub panel_shortcut: Arc<FakePanelShortcut>,
    pub clock: Arc<FixedClock>,
    pub network_probe: Arc<FakeNetworkProbe>,
}

impl Doubles {
    pub fn ports(&self) -> Ports {
        Ports {
            latest_version_source: self.latest_version_source.clone(),
            update_store: self.update_store.clone(),
            pull_request_source: self.pull_request_source.clone(),
            authentication: self.authentication.clone(),
            credential_store: self.credential_store.clone(),
            snapshot_store: self.snapshot_store.clone(),
            settings_store: self.settings_store.clone(),
            notifier: self.notifier.clone(),
            tray: self.tray.clone(),
            screen_events: self.screen_events.clone(),
            browser: self.browser.clone(),
            system_languages: self.system_languages.clone(),
            login_item: self.login_item.clone(),
            panel_shortcut: self.panel_shortcut.clone(),
            clock: self.clock.clone(),
            network_probe: self.network_probe.clone(),
        }
    }
}

#[cfg(test)]
mod sessions;
#[cfg(test)]
pub(crate) use sessions::{
    READY, english, first_row_shows_dot, logged_out, panel, repository, request, signed_in,
    signed_in_for, signed_in_with_locales, with_request, with_requests, with_review_requests,
};

#[cfg(test)]
pub(crate) mod fixtures;

#[cfg(test)]
pub(crate) mod strategies;
