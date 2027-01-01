use pr_nudger_application::{
    ports::ScreenEvents,
    view_state::{PanelState, SettingsState},
};
use pr_nudger_presentation::ipc::dto::{PanelStateDto, SettingsStateDto};
use tauri::{AppHandle, Emitter, Runtime};

const PANEL_STATE: &str = "panel-state";
const SETTINGS_STATE: &str = "settings-state";

pub struct TauriScreenEvents<R: Runtime = tauri::Wry>(AppHandle<R>);

impl<R: Runtime> TauriScreenEvents<R> {
    pub fn new(app: AppHandle<R>) -> Self {
        Self(app)
    }
}

#[async_trait::async_trait]
impl<R: Runtime> ScreenEvents for TauriScreenEvents<R> {
    async fn panel_changed(&self, state: &PanelState) {
        if let Err(error) = self.0.emit(PANEL_STATE, PanelStateDto::from(state)) {
            tracing::warn!(%error, event = PANEL_STATE, "Failed to emit screen event");
        }
    }
    async fn settings_changed(&self, state: &SettingsState) {
        if let Err(error) = self.0.emit(SETTINGS_STATE, SettingsStateDto::from(state)) {
            tracing::warn!(%error, event = SETTINGS_STATE, "Failed to emit screen event");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pr_nudger_application::{session::SyncStatus, view_state::PanelAccess};
    use pr_nudger_domain::{
        display::DisplayTree,
        identity::{Account, Host, Login},
        language::{Locale, ShippedLocales},
        search::SearchQuery,
        settings::{AccessScope, Settings, View},
    };
    use std::sync::mpsc;
    use tauri::{Listener, test};

    #[test]
    fn the_screens_listen_for_the_same_event_names() {
        let client = include_str!("../../../../../src/ipc/tauriClient.ts");
        for name in [PANEL_STATE, SETTINGS_STATE] {
            assert!(
                client.contains(&format!(r#""{name}""#)),
                "missing event {name}"
            );
        }
    }

    #[test]
    fn emits_both_states() {
        let app = test::mock_app();
        let events = TauriScreenEvents::new(app.handle().clone());
        let (tx, rx) = mpsc::channel();
        for name in [PANEL_STATE, SETTINGS_STATE] {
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
            dark_appearance: Default::default(),
            locale: locale.clone(),
            account: Some(account.clone()),
            avatar_url: None,
            access: PanelAccess::LoggedIn,
            view: View::ForYou,
            query: SearchQuery::parse("Retry  test"),
            badge: pr_nudger_domain::attention::BadgeCount::new(0),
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
        assert_eq!(name, PANEL_STATE);
        assert_eq!(payload["query"], "retry test");
        assert_eq!(payload["access"]["kind"], "loggedIn");
        assert_eq!(payload["truncated"], true);
        let (name, payload) = rx.try_recv().unwrap();
        assert_eq!(name, SETTINGS_STATE);
        assert_eq!(payload["account"]["login"], "mika");
        assert_eq!(payload["scope"], "publicOnly");
    }
}
