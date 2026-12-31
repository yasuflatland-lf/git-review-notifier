import type { PanelTab, SectionLists } from "@/components/SectionList";
import type { DisplayTreeDto } from "@/ipc/generated/DisplayTreeDto";

/** Both lists while the search field is open, otherwise only the list of the selected tab. */
export function visibleLists(
  tree: DisplayTreeDto,
  tab: PanelTab,
  searchOpen: boolean,
): SectionLists {
  return {
    toDo: searchOpen || tab === "toDo" ? tree.toDo : [],
    watching: searchOpen || tab === "watching" ? tree.watching : [],
  };
}
