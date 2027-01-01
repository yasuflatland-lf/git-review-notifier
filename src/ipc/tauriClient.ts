import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { IpcClient } from "./client";

function subscribe<T>(name: string, listener: (state: T) => void) {
  let active = true;
  const pending = listen<T>(name, ({ payload }) => {
    if (active) listener(payload);
  }).catch((error) => {
    console.error(`listen ${name} failed`, error);
    return () => {};
  });
  return () => {
    if (!active) return;
    active = false;
    void pending.then((unlisten) => unlisten());
  };
}

export const tauriClient: IpcClient = {
  panelState: () => invoke("panel_state"),
  setView: (view) => invoke("set_view", { view }),
  setSearchQuery: (query) => invoke("set_search_query", { query }),
  setCollapsed: (key, collapsed) => invoke("set_collapsed", { key, collapsed }),
  refresh: () => invoke("refresh"),
  openTarget: (url) => invoke("open_target", { url }),
  panelClosed: () => invoke("panel_closed"),
  resizePanel: (height) => invoke("resize_panel", { height }),
  openSettings: () => invoke("open_settings"),
  permissionChoices: () => invoke("permission_choices"),
  startLogin: (scope) => invoke("start_login", { scope }),
  cancelLogin: () => invoke("cancel_login"),
  loginWithToken: (token) => invoke("login_with_token", { token }),
  logOut: () => invoke("log_out"),
  settingsState: () => invoke("settings_state"),
  repositories: (query) => invoke("repositories", { query }),
  setRepositoryMuted: (repository, muted) => invoke("set_repository_muted", { repository, muted }),
  setBotTrusted: (login, trusted) => invoke("set_bot_trusted", { login, trusted }),
  setFading: (fading) => invoke("set_fading", { fading }),
  setDarkAppearance: (appearance) => invoke("set_dark_appearance", { appearance }),
  setLanguage: (preference) => invoke("set_language", { preference }),
  setLaunchAtLogin: (enabled) => invoke("set_launch_at_login", { enabled }),
  setShortcut: (keys) => invoke("set_shortcut", { keys }),
  savePatterns: (patterns) => invoke("save_patterns", { patterns }),
  previewPattern: (source) => invoke("preview_pattern", { source }),
  onPanelState: (listener) => subscribe("panel-state", listener),
  onSettingsState: (listener) => subscribe("settings-state", listener),
};
