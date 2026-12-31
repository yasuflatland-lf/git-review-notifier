import { type RefObject, useId, useLayoutEffect, useRef, useState } from "react";
import { type SectionLists, selectableIds } from "@/components/SectionList";
import type { CollapseKeyDto } from "@/ipc/generated/CollapseKeyDto";
import { currentSelection, nextSelection } from "./nextSelection";

export function useSelection(
  tree: SectionLists,
  input: RefObject<HTMLInputElement | null>,
  onToggle: (key: CollapseKeyDto, desired?: boolean) => void,
  bannerId?: string,
) {
  const prefix = useId();
  const list = useRef<HTMLDivElement>(null);
  const ids = selectableIds(tree);
  if (bannerId) ids.unshift(bannerId);
  const [selected, select] = useState(() => currentSelection(ids, null));
  const selectedId = currentSelection(ids, selected);
  if (selected !== selectedId) select(selectedId);

  const reveal = useRef(false);
  function element() {
    return list.current?.querySelector<HTMLElement>("[data-selected]");
  }
  function button(target: HTMLElement | null | undefined) {
    // Rows stretch their title button across the whole selection.
    return target?.matches("button") ? target : target?.querySelector("button");
  }
  useLayoutEffect(() => {
    const target = element();
    const viewport = list.current?.querySelector('[data-slot="scroll-area-viewport"]');
    const active = button(target);
    if (viewport && input.current) {
      viewport.id ||= prefix;
      input.current.setAttribute("aria-controls", viewport.id);
      if (active && selectedId) {
        active.id ||= prefix + encodeURIComponent(selectedId);
        input.current.setAttribute("aria-activedescendant", active.id);
      } else input.current.removeAttribute("aria-activedescendant");
    }
    if (reveal.current) {
      target?.scrollIntoView?.({ block: "nearest" });
      reveal.current = false;
    }
  });

  function move(step: number) {
    const next = nextSelection(ids, selectedId, step);
    if (next !== selectedId) {
      reveal.current = true;
      select(next);
    }
  }

  function reset() {
    select(currentSelection(ids, null));
    scrollToTop();
  }

  function scrollToTop() {
    const viewport = list.current?.querySelector('[data-slot="scroll-area-viewport"]');
    if (viewport) viewport.scrollTop = 0;
  }

  function activate() {
    const target = element();
    if (!target || target.hasAttribute("aria-expanded")) return;
    button(target)?.click();
  }

  // The shared heading supplies its collapse key synchronously on click.
  const desired = useRef<boolean | undefined>(undefined);
  function expand(open: boolean) {
    const target = element();
    if (!target?.hasAttribute("aria-expanded")) return;
    desired.current = !open;
    try {
      target.click();
    } finally {
      desired.current = undefined;
    }
  }
  function toggle(key: CollapseKeyDto) {
    onToggle(key, desired.current);
  }
  return { toggle, list, selectedId, select, move, reset, scrollToTop, activate, expand };
}
