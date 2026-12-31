import { expect, test } from "vitest";
import { shortcutLabel } from "./shortcutLabel";

const modifiers = ["control", "alt", "shift", "meta"] as const;

for (const platform of ["macos", "windows", "linux"] as const) {
  test.each(["K", "/"])(`${platform} labels every modifier combination with %s`, (keyLabel) => {
    const mac = platform === "macos";
    const labels = mac ? ["⌃", "⌥", "⇧", "⌘"] : ["Ctrl", "Alt", "Shift", "Win"];
    for (let mask = 1; mask < 1 << modifiers.length; mask++) {
      const selected = (_: string, index: number) => Boolean(mask & (1 << index));
      const shortcut = { modifiers: modifiers.filter(selected), keyLabel };
      expect(shortcutLabel(shortcut, platform)).toBe(
        [...labels.filter(selected), keyLabel].join(mac ? "" : "+"),
      );
    }
  });
}
