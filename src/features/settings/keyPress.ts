import type { KeyPressDto } from "@/ipc/generated/KeyPressDto";

export type PressedKey = Pick<
  KeyboardEvent,
  "key" | "code" | "repeat" | "ctrlKey" | "altKey" | "shiftKey" | "metaKey"
>;

export type KeyPressOutcome =
  | { kind: "passThrough" } // Tab or Shift+Tab: the browser moves focus
  | { kind: "cancel" } // Escape, with or without modifiers
  | { kind: "ignore" } // keep recording
  | { kind: "record"; keys: KeyPressDto };

export function readKeyPress(event: PressedKey): KeyPressOutcome {
  const { key, code, repeat, ctrlKey, altKey, shiftKey, metaKey } = event;
  if (key === "Tab" && !ctrlKey && !altKey && !metaKey) return { kind: "passThrough" };
  if (key === "Escape") return { kind: "cancel" };
  if (!code || repeat || /^(Control|Alt|Shift|Meta)(Left|Right)?$/.test(code)) {
    return { kind: "ignore" };
  }

  const modifiers: KeyPressDto["modifiers"] = [];
  if (ctrlKey) modifiers.push("control");
  if (altKey) modifiers.push("alt");
  if (shiftKey) modifiers.push("shift");
  if (metaKey) modifiers.push("meta");
  if (!modifiers.length) return { kind: "ignore" };
  return { kind: "record", keys: { modifiers, code } };
}
