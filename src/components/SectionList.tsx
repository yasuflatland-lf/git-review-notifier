import type { ReactNode } from "react";
import { useT } from "@/i18n";
import type { CollapseKeyDto } from "@/ipc/generated/CollapseKeyDto";
import type { DisplayTreeDto } from "@/ipc/generated/DisplayTreeDto";
import type { RowDto } from "@/ipc/generated/RowDto";
import type { SectionKeyDto } from "@/ipc/generated/SectionKeyDto";
import { GroupHeader } from "./GroupHeader";
import { PullRequestRow } from "./PullRequestRow";
import { actorId, repositoryName, rowId, statusId } from "./rowIds";
import { SectionHeader } from "./SectionHeader";
import { ScrollArea } from "./ui/scroll-area";

type Props = {
  tree: DisplayTreeDto;
  selectedId: string | null;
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
  teamRequest: "panel.section.team_request",
} as const;

function sectionId(key: SectionKeyDto) {
  return key.kind === "category"
    ? `category:${key.category}`
    : `repository:${repositoryName(key.repository)}`;
}
function groupId(key: SectionKeyDto, group: string) {
  return `group:${sectionId(key)}:${group}`;
}
export function selectableIds(tree: DisplayTreeDto) {
  const ids: string[] = [];
  function addRow(row: RowDto) {
    const id = rowId(row);
    ids.push(id);
    for (const line of row.actorLines) ids.push(actorId(id, line));
    if (row.statusLine) ids.push(statusId(id));
  }
  for (const { key, entries, collapsed } of tree.sections) {
    ids.push(sectionId(key));
    if (collapsed) continue;
    for (const entry of entries) {
      if (entry.kind === "row") addRow(entry.row);
      else {
        ids.push(groupId(key, entry.group.key));
        if (!entry.group.collapsed) entry.group.rows.forEach(addRow);
      }
    }
  }
  return ids;
}
export function SectionList({
  tree,
  selectedId,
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
        emphasis={row.emphasis}
        indent={indent}
        selectedPart={selectedId}
        now={now}
        onSelect={onSelect}
        onOpen={onOpen}
      />
    );
  }
  return (
    <ScrollArea className="flex min-h-0 flex-col overflow-hidden">
      {before}
      <div className="px-5 pb-5 *:not-first:mt-8 *:not-first:border-t *:not-first:border-panel-separator *:not-first:pt-8">
        {tree.sections.map(({ key, count, muted, collapsed, entries }) => {
          const id = sectionId(key);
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
                const gid = groupId(key, group.key);
                return (
                  <GroupHeader
                    key={gid}
                    groupKey={group.label}
                    count={group.count}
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
