import type { ReactNode } from "react";
import { useT } from "@/i18n";
import type { CollapseKeyDto } from "@/ipc/generated/CollapseKeyDto";
import type { DisplayTreeDto } from "@/ipc/generated/DisplayTreeDto";
import type { RowDto } from "@/ipc/generated/RowDto";
import type { SectionKeyDto } from "@/ipc/generated/SectionKeyDto";
import { GroupHeader } from "./GroupHeader";
import { PullRequestRow } from "./PullRequestRow";
import { detailIds, repositoryName, rowId } from "./rowIds";
import { SectionHeader } from "./SectionHeader";
import { ScrollArea } from "./ui/scroll-area";

export type PanelTab = "toDo" | "watching";
export type SectionLists = Pick<DisplayTreeDto, PanelTab>;
function sections(tree: SectionLists) {
  return (["toDo", "watching"] as const).flatMap((tab) =>
    tree[tab].map((section) => ({ tab, section })),
  );
}

type Props = {
  tree: SectionLists;
  selectedId: string | null;
  isOpen: (row: RowDto) => boolean;
  onToggleDetails: (id: string) => void;
  onSelect: (id: string) => void;
  onOpen: (url: string) => void;
  onToggle: (key: CollapseKeyDto) => void;
  now: number;
  before?: ReactNode;
  after?: ReactNode;
};
const categories = {
  respond: "panel.section.respond",
  approved: "panel.section.approved",
  review: "panel.section.review",
  reviewFollowUp: "panel.section.review_follow_up",
  teamRequest: "panel.section.team_request",
} as const;

function sectionId(tab: PanelTab, key: SectionKeyDto) {
  return key.kind === "category"
    ? `category:${tab}:${key.category}`
    : `repository:${tab}:${repositoryName(key.repository)}`;
}
function groupId(tab: PanelTab, key: SectionKeyDto, group: string) {
  return `group:${sectionId(tab, key)}:${group}`;
}
export function selectableIds(tree: SectionLists, isOpen: (row: RowDto) => boolean) {
  const ids: string[] = [];
  function addRow(row: RowDto) {
    ids.push(rowId(row));
    if (isOpen(row)) ids.push(...detailIds(row));
  }
  for (const {
    tab,
    section: { key, entries, collapsed },
  } of sections(tree)) {
    ids.push(sectionId(tab, key));
    if (collapsed) continue;
    for (const entry of entries) {
      if (entry.kind === "row") addRow(entry.row);
      else {
        ids.push(groupId(tab, key, entry.group.key));
        if (!entry.group.collapsed) entry.group.rows.forEach(addRow);
      }
    }
  }
  return ids;
}
export function SectionList({
  tree,
  selectedId,
  isOpen,
  onToggleDetails,
  onSelect,
  onOpen,
  onToggle,
  now,
  before,
  after,
}: Props) {
  const t = useT();
  function renderRow(row: RowDto, indent: boolean) {
    return (
      <PullRequestRow
        key={rowId(row)}
        row={row}
        open={isOpen(row)}
        onToggleDetails={onToggleDetails}
        indent={indent}
        selectedPart={selectedId}
        now={now}
        faded={row.fadesAt !== null && now >= row.fadesAt}
        onSelect={onSelect}
        onOpen={onOpen}
      />
    );
  }
  return (
    <ScrollArea className="flex min-h-0 flex-col overflow-hidden">
      {before}
      <div className="space-y-13 px-5 pb-5">
        {sections(tree).map(({ tab, section: { key, count, muted, collapsed, entries } }) => {
          const id = sectionId(tab, key);
          return (
            <SectionHeader
              key={id}
              name={
                key.kind === "category"
                  ? t(categories[key.category])
                  : repositoryName(key.repository)
              }
              count={count}
              muted={muted}
              collapsed={collapsed}
              selected={selectedId === id}
              onSelect={() => onSelect(id)}
              onToggle={() => onToggle({ kind: "section", section: key })}
            >
              {entries.map((entry) => {
                if (entry.kind === "row") return renderRow(entry.row, false);
                const { group } = entry;
                const gid = groupId(tab, key, group.key);
                return (
                  <GroupHeader
                    key={gid}
                    groupKey={group.label}
                    count={group.count}
                    progress={group.progress}
                    repository={group.repository}
                    collapsed={group.collapsed}
                    selected={selectedId === gid}
                    onSelect={() => onSelect(gid)}
                    onToggle={() => onToggle({ kind: "group", section: key, group: group.key })}
                  >
                    {group.rows.map((row) => renderRow(row, true))}
                  </GroupHeader>
                );
              })}
            </SectionHeader>
          );
        })}
      </div>
      {after}
    </ScrollArea>
  );
}
