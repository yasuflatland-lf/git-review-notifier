import type { PanelTab, SectionLists } from "@/components/SectionList";
import type { SyncPhaseDto } from "@/ipc/generated/SyncPhaseDto";
import { isBlankQuery } from "@/lib/search-query";

export type PanelPlaceholder =
  { kind: "skeleton" } | { kind: "noMatch" } | { kind: "empty"; tab: PanelTab };

export function panelPlaceholder(input: {
  phase: SyncPhaseDto;
  lists: SectionLists;
  matchCount: number | null;
  searchOpen: boolean;
  query: string;
  lastSuccess: number | null;
  tab: PanelTab;
}): PanelPlaceholder | undefined {
  const { phase, lists, matchCount, searchOpen, query, lastSuccess, tab } = input;
  if (phase === "firstSync") return { kind: "skeleton" };
  if (lists.toDo.length || lists.watching.length) return undefined;
  if (matchCount === 0 && searchOpen && !isBlankQuery(query)) return { kind: "noMatch" };
  if (matchCount === null && lastSuccess !== null) return { kind: "empty", tab };
}
