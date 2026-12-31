use crate::{panel_window, settings_window, shell::ShellActions};
use grn_domain::language::Locale;
use grn_infrastructure::messages::Messages;
use std::sync::Arc;
use tauri::{
    AppHandle, Manager,
    menu::{Menu, MenuItem},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MenuItemId {
    Open,
    Refresh,
    Settings,
    Quit,
}

impl MenuItemId {
    pub(crate) const ALL: [Self; 4] = [Self::Open, Self::Refresh, Self::Settings, Self::Quit];

    /// The id of the menu item. It is also the catalog key of its label.
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Open => "tray.open",
            Self::Refresh => "tray.refresh",
            Self::Settings => "tray.settings",
            Self::Quit => "tray.quit",
        }
    }

    pub(crate) fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|item| item.key() == id)
    }
}

pub(crate) fn menu(
    app: &AppHandle,
    messages: &Messages,
    locale: &Locale,
) -> tauri::Result<Menu<tauri::Wry>> {
    let menu = Menu::new(app)?;
    for item in MenuItemId::ALL {
        let key = item.key();
        menu.append(&MenuItem::with_id(
            app,
            key,
            messages.text(locale, key, &[]),
            true,
            None::<&str>,
        )?)?;
    }
    Ok(menu)
}

pub(crate) fn on_menu(app: &AppHandle, event: tauri::menu::MenuEvent) {
    let shell = app.state::<Arc<dyn ShellActions>>();
    match MenuItemId::from_id(event.id.as_ref()) {
        Some(MenuItemId::Open) => {
            if let Err(error) = panel_window::show_panel(app) {
                tracing::warn!(%error, "Could not show panel");
            }
        }
        Some(MenuItemId::Refresh) => shell.refresh(),
        Some(MenuItemId::Settings) => {
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                if let Err(error) = settings_window::open_settings(&app).await {
                    tracing::warn!(%error, "Could not open settings");
                }
            });
        }
        Some(MenuItemId::Quit) => shell.quit(),
        None => (),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_menu_item_id_round_trips() {
        for item in MenuItemId::ALL {
            assert_eq!(MenuItemId::from_id(item.key()), Some(item));
        }
        assert_eq!(MenuItemId::from_id(concat!("tray", ".unknown")), None);
    }
}
