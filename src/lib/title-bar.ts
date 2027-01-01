import { currentPlatform } from "./platform";

/** True in the settings window on macOS, where the page is drawn under a transparent title bar. */
export function underTitleBar(): boolean {
  return document.documentElement.dataset.window === "settings" && currentPlatform() === "macos";
}

/** Attributes that let an element drag the window where the page lies under the title bar. */
export function titleBarDrag(): { "data-tauri-drag-region"?: "deep" } {
  return underTitleBar() ? { "data-tauri-drag-region": "deep" } : {};
}
