import type { ShortcutDto } from "@/ipc/generated/ShortcutDto";
import type { Platform } from "@/lib/platform";

export function shortcutLabel({ modifiers, keyLabel }: ShortcutDto, platform: Platform): string {
  const mac = platform === "macos";
  const labels = mac
    ? { control: "⌃", alt: "⌥", shift: "⇧", meta: "⌘" }
    : { control: "Ctrl", alt: "Alt", shift: "Shift", meta: "Win" };
  return [...modifiers.map((modifier) => labels[modifier]), keyLabel].join(mac ? "" : "+");
}
