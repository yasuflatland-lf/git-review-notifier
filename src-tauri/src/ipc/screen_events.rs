use grn_application::{
    ports::ScreenEvents,
    view_state::{PanelState, SettingsState},
};
use grn_presentation::ipc::dto::{PanelStateDto, SettingsStateDto};
use tauri::{AppHandle, Emitter, Runtime};

pub(crate) struct TauriScreenEvents<R: Runtime = tauri::Wry>(AppHandle<R>);

impl<R: Runtime> TauriScreenEvents<R> {
    pub(crate) fn new(app: AppHandle<R>) -> Self {
        Self(app)
    }
}

#[async_trait::async_trait]
impl<R: Runtime> ScreenEvents for TauriScreenEvents<R> {
    async fn panel_changed(&self, state: &PanelState) {
        if let Err(error) = self.0.emit("panel-state", PanelStateDto::from(state)) {
            tracing::warn!(%error, event = "panel-state", "Failed to emit screen event");
        }
    }
    async fn settings_changed(&self, state: &SettingsState) {
        if let Err(error) = self.0.emit("settings-state", SettingsStateDto::from(state)) {
            tracing::warn!(%error, event = "settings-state", "Failed to emit screen event");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use grn_application::{session::SyncStatus, view_state::PanelAccess};
    use grn_domain::{
        display::DisplayTree,
        identity::{Account, Host, Login},
        language::{Locale, ShippedLocales},
        search::SearchQuery,
        settings::{AccessScope, Settings, View},
    };
    use std::sync::mpsc;
    use tauri::{Listener, test};

    #[test]
    fn emits_both_states() {
        let app = test::mock_app();
        let events = TauriScreenEvents::new(app.handle().clone());
        let (tx, rx) = mpsc::channel();
        for name in ["panel-state", "settings-state"] {
            let tx = tx.clone();
            app.listen(name, move |event| {
                tx.send((
                    name,
                    serde_json::from_str::<serde_json::Value>(event.payload()).unwrap(),
                ))
                .unwrap()
            });
        }
        let account = Account::new(
            Host::new("github.com").unwrap(),
            Login::new("mika").unwrap(),
        );
        let shipped_locales = ShippedLocales::new(vec!["en".into()]).unwrap();
        let locale = Locale::new("en", &shipped_locales).unwrap();
        let panel = PanelState {
            locale: locale.clone(),
            account: Some(account.clone()),
            avatar_url: None,
            access: PanelAccess::LoggedIn,
            view: View::ForYou,
            query: SearchQuery::parse("Retry  test"),
            badge: grn_domain::attention::BadgeCount::new(0),
            tree: DisplayTree::new(vec![], vec![], Some(0)),
            sync: SyncStatus::default(),
            truncated: true,
            update: None,
        };
        let settings = SettingsState {
            locale,
            settings: Settings::default_for(account.clone()),
            account,
            scope: AccessScope::PublicOnly,
            shipped_locales,
        };
        tauri::async_runtime::block_on(async {
            events.panel_changed(&panel).await;
            events.settings_changed(&settings).await;
        });
        let (name, payload) = rx.try_recv().unwrap();
        assert_eq!(name, "panel-state");
        assert_eq!(payload["query"], "retry test");
        assert_eq!(payload["access"]["kind"], "loggedIn");
        assert_eq!(payload["truncated"], true);
        let (name, payload) = rx.try_recv().unwrap();
        assert_eq!(name, "settings-state");
        assert_eq!(payload["account"]["login"], "mika");
        assert_eq!(payload["scope"], "publicOnly");
    }
}
