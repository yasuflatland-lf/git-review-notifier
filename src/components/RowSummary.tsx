import { useT } from "@/i18n";
import type { RowDto } from "@/ipc/generated/RowDto";
import { ActionBadge } from "./ActionBadge";
import { MarkedText } from "./MarkedText";
import { MutedMark } from "./MutedMark";
import { messageSlots } from "./messageSlots";
import { BlockerMark, StatusLabel } from "./StatusLine";
import { Tag } from "./Tag";

export function RowSummary({
  row,
  id,
  expanded = false,
}: {
  expanded?: boolean;
  row: RowDto;
  id: string;
}) {
  const t = useT();
  if (!row.summary) return null;
  const { signal, lead, others, blockers } = row.summary;
  const name = lead && <MarkedText key="name" text={lead} />;
  return (
    <div className="mt-3 flex items-center gap-5 text-11 text-row-secondary-text">
      {!expanded && blockers.length > 0 && (
        <Tag iconOnly>
          <BlockerMark blockers={blockers} id={`${id}-blockers`} />
        </Tag>
      )}
      <Tag>
        {signal.kind === "status" ? (
          <StatusLabel readiness={signal.readiness} summaryId={`${id}-action`} />
        ) : (
          <ActionBadge signal={signal} id={`${id}-action`} />
        )}
      </Tag>
      {lead && (
        <Tag shrink id={`${id}-actor`}>
          <span className="truncate">
            {others
              ? messageSlots(t("row.more_people", { count: others }), { "{name}": name })
              : name}
          </span>
        </Tag>
      )}
      {row.muted && <MutedMark id={`${id}-muted`} />}
    </div>
  );
}
