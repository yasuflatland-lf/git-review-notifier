import type { SectionLists } from "@/components/SectionList";
import type { CollapseKeyDto } from "@/ipc/generated/CollapseKeyDto";
import { useIpc } from "@/ipc/IpcProvider";
import { collapsedState } from "./collapsedState";
import { usePending } from "./usePending";

/** Sends `setCollapsed` unless the latest request for the key already asked for that state. */
export function useCollapseToggle(
  lists: SectionLists,
): (key: CollapseKeyDto, desired?: boolean) => void {
  const ipc = useIpc();
  const pendingCollapse = usePending<boolean>();
  function toggle(key: CollapseKeyDto, desired?: boolean) {
    const id = JSON.stringify(key);
    const collapsed = collapsedState([...lists.toDo, ...lists.watching], key);
    const current = pendingCollapse.value(id) ?? collapsed;
    const next = desired ?? !current;
    if (next !== current) pendingCollapse.request(id, next, ipc.setCollapsed(key, next));
  }

  return toggle;
}
