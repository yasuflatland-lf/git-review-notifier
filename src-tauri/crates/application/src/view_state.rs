use crate::session::{LoginState, SyncStatus};
use pr_nudger_domain::{
    appearance::DarkAppearance,
    attention::BadgeCount,
    display::DisplayTree,
    identity::Account,
    language::{Locale, ShippedLocales},
    search::SearchQuery,
    settings::{AccessScope, Settings, View},
    update::AppVersion,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PanelState {
    pub locale: Locale,
    pub dark_appearance: DarkAppearance,
    pub access: PanelAccess,
    /// Present when logged in, including while the panel shows the Done screen.
    pub account: Option<Account>,
    pub avatar_url: Option<String>,
    pub view: View,
    pub query: SearchQuery,
    pub badge: BadgeCount,
    pub tree: DisplayTree,
    pub sync: SyncStatus,
    pub truncated: bool,
    pub update: Option<AppVersion>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PanelAccess {
    LoggedIn,
    Login(LoginState),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettingsState {
    pub locale: Locale,
    pub settings: Settings,
    pub account: Account,
    pub scope: AccessScope,
    pub shipped_locales: ShippedLocales,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrayState {
    pub badge: BadgeCount,
    pub new_activity: bool,
    pub cannot_fetch: bool,
}
