import { type RefObject, useId, useLayoutEffect, useRef, useState } from "react";
import { detailIds, rowId } from "@/components/rowIds";
import { type SectionLists, selectableIds } from "@/components/SectionList";
import type { CollapseKeyDto } from "@/ipc/generated/CollapseKeyDto";
import type { RowDto } from "@/ipc/generated/RowDto";
import { currentSelection, nextSelection } from "./nextSelection";
import {
  allClosed,
  closeRow,
  type Disclosure,
  openRow,
  settle,
  step,
  toggleRow,
} from "./rowDisclosure";

export function useSelection(
  tree: SectionLists,
  input: RefObject<HTMLInputElement | null>,
  onToggle: (key: CollapseKeyDto, desired?: boolean) => void,
  searching: boolean,
  bannerId?: string,
) {
  const prefix = useId();
  const list = useRef<HTMLDivElement>(null);
  const [state, setState] = useState(allClosed);
  const [beforeSearch, remember] = useState<Disclosure | null>(null);
  const restoring = !searching && beforeSearch !== null;
  // Switch disclosure before React commits the list or falls back to the first row.
  if (searching && !beforeSearch) remember(state);
  if (restoring) {
    setState(beforeSearch);
    remember(null);
  }
  function heldOpen(row: RowDto) {
    return searching && row.detailsMatched;
  }
  function isOpen(row: RowDto) {
    return (restoring ? beforeSearch : state).open.has(rowId(row)) || heldOpen(row);
  }
  const rows = new Map<string, RowDto>();
  const ids = selectableIds(tree, (row) => {
    rows.set(rowId(row), row);
    return isOpen(row);
  });
  if (bannerId) ids.unshift(bannerId);
  const [selected, select] = useState(() => currentSelection(ids, null));
  const parent = restoring && selected && !ids.includes(selected) ? detailRow(selected) : undefined;
  const selectedId = currentSelection(ids, parent ? rowId(parent) : selected);
  const selectedRow = selectedId ? rows.get(selectedId) : undefined;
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
      const card = selectedRow && target?.closest("[data-open]");
      (card ?? target)?.scrollIntoView?.({ block: "nearest" });
      reveal.current = false;
    }
  });

  function revealSelection(next: string | null) {
    if (next === selectedId) return;
    reveal.current = true;
    select(next);
  }

  function point(id: string) {
    setState(settle);
    select(id);
  }

  function toggleDetails(id: string) {
    const row = rows.get(id);
    if (row && !heldOpen(row)) setState(toggleRow(state, id));
  }

  function detailRow(id: string | null) {
    if (!id || rows.has(id)) return;
    for (const row of rows.values()) {
      if (detailIds(row).includes(id)) return row;
    }
  }

  function move(delta: number) {
    if (searching) {
      setState(settle);
      return revealSelection(nextSelection(ids, selectedId, delta));
    }
    const parent = detailRow(selectedId);
    if (parent) return revealSelection(nextSelection(detailIds(parent), selectedId, delta));
    const main = selectableIds(tree, () => false);
    if (bannerId) main.unshift(bannerId);
    const next = nextSelection(main, selectedId, delta);
    const from = selectedId && rows.has(selectedId) ? selectedId : null;
    const to = next && rows.has(next) ? next : null;
    setState(step(state, from, to));
    revealSelection(next);
  }

  function left() {
    const parent = detailRow(selectedId);
    if (parent) return revealSelection(rowId(parent));
    if (!selectedRow) return expand(false);
    if (!heldOpen(selectedRow)) setState(closeRow(state, rowId(selectedRow)));
  }

  function right() {
    const row = selectedRow;
    if (!row) return expand(true);
    const [first] = detailIds(row);
    if (!first) return;
    if (isOpen(row)) revealSelection(first);
    else {
      reveal.current = true;
      setState(openRow(state, rowId(row)));
    }
  }

  function reset() {
    remember(null);
    setState(allClosed);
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
  return {
    toggle,
    list,
    selectedId,
    point,
    move,
    reset,
    scrollToTop,
    activate,
    canNavigateDetails: (right: boolean) => !!selectedRow || (!right && !!detailRow(selectedId)),
    left,
    right,
    isOpen,
    toggleDetails,
  };
}
