import { useLayoutEffect, useRef, useState } from "react";
import { selectableIds } from "@/components/SectionList";
import type { DisplayTreeDto } from "@/ipc/generated/DisplayTreeDto";

export function useSelection(tree: DisplayTreeDto, bannerId?: string) {
  const list = useRef<HTMLDivElement>(null);
  const ids = selectableIds(tree);
  if (bannerId) ids.unshift(bannerId);
  // A row always precedes its actor and status lines in display order.
  const first = ids.find((id) => id.startsWith("pr:")) ?? null;
  const [selected, select] = useState(first);
  const selectedId = selected && ids.includes(selected) ? selected : first;
  if (selected !== selectedId) select(selectedId);

  const reveal = useRef(false);
  function element() {
    return list.current?.querySelector<HTMLElement>("[data-selected]");
  }
  useLayoutEffect(() => {
    if (reveal.current) {
      element()?.scrollIntoView?.({ block: "nearest" });
      reveal.current = false;
    }
  });

  function move(step: number) {
    const index = selectedId ? ids.indexOf(selectedId) : -1;
    const next = ids[Math.max(0, index + step)];
    if (next && next !== selectedId) {
      reveal.current = true;
      select(next);
    }
  }

  function reset() {
    select(first);
    const viewport = list.current?.querySelector('[data-slot="scroll-area-viewport"]');
    if (viewport) viewport.scrollTop = 0;
  }

  function activate() {
    const target = element();
    if (!target || target.hasAttribute("aria-expanded")) return;
    // Rows stretch their title button across the whole selection.
    (target.matches("button") ? target : target.querySelector("button"))?.click();
  }

  function expand(open: boolean) {
    const target = element();
    if (target?.getAttribute("aria-expanded") === String(!open)) target.click();
  }
  return { list, selectedId, select, move, reset, activate, expand };
}
