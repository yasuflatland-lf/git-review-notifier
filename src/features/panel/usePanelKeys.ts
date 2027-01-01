import { type RefObject, useEffect, useEffectEvent, useRef } from "react";
import { panelShortcutFor } from "./panelShortcuts";
import type { useSelection } from "./useSelection";

type Controls = {
  input: RefObject<HTMLInputElement | null>;
  searchOpen: boolean;
  openSearch: (text?: string) => void;
  closeSearch: () => void;
  selection: ReturnType<typeof useSelection>;
  onFocus: () => void;
  switchTab: () => void;
  refresh: () => void;
  settings: () => void;
};

export function usePanelKeys(close: () => void, controls?: Controls) {
  const composing = useRef(false);
  const keydown = useEffectEvent((event: KeyboardEvent) => {
    if (event.isComposing || event.keyCode === 229 || composing.current) return;
    const { key } = event;
    const shortcut = (event.ctrlKey || event.metaKey) && !event.getModifierState("AltGraph");
    if (key === "Escape") {
      if (controls?.searchOpen) controls.closeSearch();
      else close();
    } else if (!controls) {
      return;
    } else if (shortcut) {
      switch (panelShortcutFor(key)) {
        case "search":
          controls.openSearch();
          break;
        case "refresh":
          controls.refresh();
          break;
        case "settings":
          controls.settings();
          break;
        default:
          return;
      }
    } else {
      const { selection, input, searchOpen } = controls;
      switch (key) {
        case "ArrowDown":
          selection.move(1, searchOpen);
          break;
        case "ArrowUp":
          selection.move(-1, searchOpen);
          break;
        case "Enter":
          if (!event.repeat) selection.activate();
          break;
        case "Tab":
          if (!searchOpen) controls.switchTab();
          break;
        case "ArrowLeft":
        case "ArrowRight": {
          const right = key === "ArrowRight";
          if (searchOpen) {
            const field = input.current;
            field?.focus();
            if (
              !field ||
              event.shiftKey ||
              event.altKey ||
              event.ctrlKey ||
              event.metaKey ||
              field.selectionStart !== field.selectionEnd ||
              field.selectionStart !== (right ? field.value.length : 0) ||
              !selection.canNavigateDetails(right)
            ) {
              event.stopPropagation();
              return;
            }
          }
          if (right) selection.right();
          else selection.left();
          break;
        }
        default:
          if (Array.from(key).length !== 1 || (searchOpen && event.target === input.current))
            return;
          controls.openSearch(key);
      }
    }
    event.preventDefault();
    event.stopPropagation();
  });

  const focus = useEffectEvent(() => {
    controls?.onFocus();
    controls?.selection.reset();
    controls?.input.current?.focus({ preventScroll: true });
  });
  const blur = useEffectEvent(() => {
    composing.current = false;
    controls?.closeSearch();
  });
  useEffect(() => {
    function start() {
      composing.current = true;
    }
    function end() {
      composing.current = false;
    }
    // Capture before tabs or the focused button handle navigation or Enter.
    window.addEventListener("keydown", keydown, true);
    window.addEventListener("compositionstart", start, true);
    window.addEventListener("compositionend", end, true);
    window.addEventListener("focus", focus);
    window.addEventListener("blur", blur);
    return () => {
      window.removeEventListener("keydown", keydown, true);
      window.removeEventListener("compositionstart", start, true);
      window.removeEventListener("compositionend", end, true);
      window.removeEventListener("focus", focus);
      window.removeEventListener("blur", blur);
    };
  }, []);
}
