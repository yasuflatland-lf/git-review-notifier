import type { Platform } from "@/lib/platform";

export const panelShortcuts = { search: "f", refresh: "r", settings: "," } as const;
export type PanelShortcut = keyof typeof panelShortcuts;

const shortcuts = Object.keys(panelShortcuts) as PanelShortcut[];

/** The shortcut whose key equals `key` in lower case, for a `KeyboardEvent.key`. */
export function panelShortcutFor(key: string): PanelShortcut | undefined {
  const lower = key.toLowerCase();
  return shortcuts.find((shortcut) => panelShortcuts[shortcut] === lower);
}

/** "⌘R" on macOS and "Ctrl+R" elsewhere: the modifier, then the key in upper case. */
export function panelShortcutLabel(shortcut: PanelShortcut, platform: Platform): string {
  const modifier = platform === "macos" ? "⌘" : "Ctrl+";
  return modifier + panelShortcuts[shortcut].toUpperCase();
}
