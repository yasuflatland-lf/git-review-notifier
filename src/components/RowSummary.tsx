import { formatRelativeTime, useT } from "@/i18n";
import type { RowDto } from "@/ipc/generated/RowDto";
import { ActionBadge } from "./ActionBadge";
import { MarkedText } from "./MarkedText";
import { MutedMark } from "./MutedMark";
import { messageSlots } from "./messageSlots";
import { NewDot } from "./NewDot";
import { BlockerMark, StatusLabel } from "./StatusLine";

export function RowSummary({
  row,
  now,
  id,
  expanded = false,
}: {
  expanded?: boolean;
  row: RowDto;
  now: number;
  id: string;
}) {
  const t = useT();
  if (!row.summary) return null;
  const { signal, lead, others, time } = row.summary;
  const name = lead && <MarkedText key="name" text={lead} />;
  return (
    <div className="flex items-center gap-5 text-11 text-row-secondary-text">
      {signal.kind === "status" ? (
        <StatusLabel readiness={signal.readiness} summaryId={`${id}-action`} />
      ) : (
        <ActionBadge signal={signal} id={`${id}-action`} />
      )}
      {lead && (
        <span id={`${id}-actor`} className="truncate">
          {others
            ? messageSlots(t("row.more_people", { count: others }), { "{name}": name })
            : name}
        </span>
      )}
      {!expanded && <BlockerMark blockers={row.summary.blockers} id={`${id}-blockers`} />}
      {row.muted && <MutedMark id={`${id}-muted`} />}
      <span id={`${id}-time`} className="ml-auto shrink-0 whitespace-nowrap tabular-nums">
        {formatRelativeTime(time, now, t)}
      </span>
      {row.newActivity && (
        <span className="flex shrink-0">
          <NewDot id={`${id}-new`} />
        </span>
      )}
    </div>
  );
}
