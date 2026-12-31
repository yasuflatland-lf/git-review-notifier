// @vitest-environment node
import { expect, test } from "vitest";
import { panelShortcutFor, panelShortcutLabel } from "./panelShortcuts";

test.each([
  ["refresh", "macos", "⌘R"],
  ["settings", "macos", "⌘,"],
  ["refresh", "windows", "Ctrl+R"],
  ["settings", "windows", "Ctrl+,"],
  ["refresh", "linux", "Ctrl+R"],
  ["settings", "linux", "Ctrl+,"],
] as const)("labels %s on %s as %s", (shortcut, platform, expected) => {
  expect(panelShortcutLabel(shortcut, platform)).toBe(expected);
});

test.each([
  ["f", "search"],
  ["F", "search"],
  ["r", "refresh"],
  ["R", "refresh"],
  [",", "settings"],
  ["x", undefined],
] as const)("maps key %s to %s", (key, expected) => {
  expect(panelShortcutFor(key)).toBe(expected);
});
