import { GitPullRequest } from "lucide-react";
import { useId } from "react";
import { useT } from "@/i18n";
import type { RowDto } from "@/ipc/generated/RowDto";
import { cn } from "@/lib/class-names";
import { ActorActionLine } from "./ActorActionLine";
import { pressed, selection } from "./listStyles";
import { MarkedText } from "./MarkedText";
import { MutedMark } from "./MutedMark";
import { NewDot } from "./NewDot";
import { actorId, rowId, statusId } from "./rowIds";
import { SequenceTag } from "./SequenceTag";
import { StatusLine } from "./StatusLine";

type Props = {
  row: RowDto;
  emphasis: RowDto["emphasis"];
  indent: boolean;
  selectedPart: string | null;
  now: number;
  onOpen: (url: string) => void;
  onSelect?: (id: string) => void;
};

export function PullRequestRow({
  row,
  emphasis,
  indent,
  selectedPart,
  now,
  onOpen,
  onSelect,
}: Props) {
  const t = useT();
  const titleId = useId();
  const id = rowId(row);
  const selected = selectedPart === id;
  const lineSelected = selectedPart?.startsWith(`${id}:`);
  function lineProps(key: string) {
    return {
      selected: selected ? ("row" as const) : selectedPart === key,
      onOpen,
      onSelect: () => onSelect?.(key),
    };
  }
  return (
    <div
      data-selected={selected || undefined}
      className={cn(
        "relative flex gap-5 rounded-8 px-8 py-5 text-13",
        selected ? selection : lineSelected && "bg-row-soft-bg",
        emphasis === "dimmed" && !selected && !lineSelected && "*:opacity-62",
      )}
    >
      {indent && (
        <div className="flex w-13 shrink-0 justify-center mr-3">
          <span
            className={cn("w-1 -my-5", selected ? "bg-row-selection-ring" : "bg-panel-separator")}
          />
        </div>
      )}
      <div className="flex h-21 w-13 shrink-0 items-center justify-center">
        {row.newActivity && <NewDot />}
      </div>
      <div className="flex min-w-0 flex-1 flex-col gap-5">
        <div>
          <div className="flex items-start gap-8">
            {row.sequence && <SequenceTag sequence={row.sequence} />}
            <button
              type="button"
              id={titleId}
              onPointerMove={() => onSelect?.(id)}
              onClick={() => onOpen(row.url)}
              className={cn(
                "min-w-0 cursor-pointer text-left",
                emphasis === "quiet" ? "font-medium" : "font-semibold",
                emphasis === "quiet" && !selected && "text-row-secondary-text",
              )}
            >
              {/* Stretch the title target across the row, below the line buttons. */}
              <span aria-hidden="true" className={cn("row-target", pressed)} />
              <span className="line-clamp-2 wrap-anywhere">
                <MarkedText text={row.title} />
              </span>
            </button>
          </div>
          <div
            className={cn(
              "flex items-center gap-3 text-11",
              selected ? "text-row-selected-secondary-text" : "text-row-faint-text",
            )}
          >
            <GitPullRequest aria-hidden className="size-badge-icon shrink-0" />
            <span className="truncate tabular-nums">
              <MarkedText text={row.reference} />
            </span>
            {row.muted && <MutedMark />}
            {row.viewerAuthored && (
              <>
                <span aria-hidden="true">·</span>
                <span>{t("row.yours")}</span>
              </>
            )}
          </div>
        </div>
        {row.actorLines.length > 0 && (
          <div className="-mx-5 flex flex-col gap-2">
            {row.actorLines.map((line) => {
              const key = actorId(id, line);
              return (
                <ActorActionLine
                  key={key}
                  line={line}
                  now={now}
                  titleId={titleId}
                  {...lineProps(key)}
                />
              );
            })}
          </div>
        )}
        {row.statusLine && <StatusLine status={row.statusLine} {...lineProps(statusId(id))} />}
      </div>
    </div>
  );
}
