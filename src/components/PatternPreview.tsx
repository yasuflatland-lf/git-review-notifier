import { useState } from "react";
import { useT } from "@/i18n";
import type { PatternPreviewDto } from "@/ipc/generated/PatternPreviewDto";
import type { PreviewGroupDto } from "@/ipc/generated/PreviewGroupDto";
import { GroupHeader } from "./GroupHeader";
import { PullRequestRow } from "./PullRequestRow";

type Props = { preview: PatternPreviewDto; dimmed: boolean; onOpen: (url: string) => void };

export function PatternPreview({ preview, dimmed, onOpen }: Props) {
  const t = useT();
  const { outcome } = preview;
  if (outcome.kind === "rejected") return null;
  return (
    <div
      data-dimmed={dimmed}
      className="divide-y divide-panel-separator text-13 data-[dimmed=true]:opacity-45"
    >
      {outcome.groups.length === 0 && (
        <div className="px-8 py-5">{t("settings.grouping.empty")}</div>
      )}
      {outcome.groups.map((group) => (
        <PreviewGroup key={group.key} group={group} onOpen={onOpen} />
      ))}
      <div className="px-8 py-5 text-11 text-row-secondary-text">
        {t("settings.grouping.unmatched", { count: outcome.unmatched })}
      </div>
    </div>
  );
}

function PreviewGroup({ group, onOpen }: { group: PreviewGroupDto; onOpen: Props["onOpen"] }) {
  const t = useT();
  const [collapsed, setCollapsed] = useState(false);
  const now = Date.now();
  return (
    <GroupHeader
      groupKey={t("settings.grouping.group", { count: group.count, group: group.label })}
      repository={group.repository}
      collapsed={collapsed}
      selected={false}
      onToggle={() => setCollapsed(!collapsed)}
    >
      {group.members.map((row) => (
        <PullRequestRow
          key={row.url}
          row={row}
          emphasis={row.emphasis}
          indent
          selectedPart={null}
          now={now}
          onOpen={onOpen}
        />
      ))}
    </GroupHeader>
  );
}
