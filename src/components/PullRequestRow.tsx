import { ChevronRight } from "lucide-react";
import { useId } from "react";
import { useT } from "@/i18n";
import type { RowDto } from "@/ipc/generated/RowDto";
import { cn } from "@/lib/class-names";
import { ActorActionLine } from "./ActorActionLine";
import { pressed, selection, selectionFill, selectionRing } from "./listStyles";
import { MarkedText } from "./MarkedText";
import { MutedMark } from "./MutedMark";
import { NewDot } from "./NewDot";
import { RowReference } from "./RowReference";
import { RowSummary } from "./RowSummary";
import { RowTime } from "./RowTime";
import { actorId, detailIds, referenceId, rowId, statusId } from "./rowIds";
import { SequenceTag } from "./SequenceTag";
import { StatusLine } from "./StatusLine";

type Props = {
  row: RowDto;
  indent: boolean;
  selectedPart: string | null;
  now: number;
  onOpen: (url: string) => void;
  onSelect?: (id: string) => void;
  open?: boolean;
  faded?: boolean;
  onToggleDetails?: (id: string) => void;
};

export function PullRequestRow({
  row,
  indent,
  selectedPart,
  now,
  onOpen,
  onSelect,
  open = false,
  faded = false,
  onToggleDetails,
}: Props) {
  const t = useT();
  const titleId = useId();
  const id = rowId(row);
  const selected = selectedPart === id;
  const { summary } = row;
  const expanded = open && !!summary;
  const showCardRing =
    expanded && (selected || (selectedPart !== null && detailIds(row).includes(selectedPart)));
  const wrapTitle = summary && (expanded || row.title.ranges.length > 0);
  const reference = referenceId(id);
  const showReference = row.showReference && !expanded;
  const referenceContent = (
    <RowReference
      reference={row.reference}
      viewerAuthored={row.viewerAuthored}
      tone={summary ? "tertiary" : "secondary"}
    />
  );
  const label = summary
    ? [
        row.sequence && `${titleId}-sequence`,
        titleId,
        `${titleId}-action`,
        summary.lead && `${titleId}-actor`,
        !expanded && summary.blockers.length > 0 && `${titleId}-blockers`,
        row.muted && `${titleId}-muted`,
        `${titleId}-time`,
        row.newActivity && `${titleId}-new`,
        row.showReference && `${titleId}-reference`,
      ]
        .filter(Boolean)
        .join(" ")
    : undefined;
  const point = () => onSelect?.(id);
  function lineProps(key: string) {
    return {
      selected: selectedPart === key,
      onOpen,
      onSelect: () => onSelect?.(key),
    };
  }
  return (
    <div
      data-open={expanded || undefined}
      className={cn("row-card rounded-8 text-13", expanded && "bg-row-soft-bg")}
    >
      {indent && (
        <div data-slot="indent" className="absolute ml-8 flex h-full w-13 justify-center">
          <span className="w-1 bg-panel-separator" />
        </div>
      )}
      <div
        data-selected={selected || undefined}
        className={cn(
          "relative rounded-8",
          expanded ? "px-8 pt-8" : "min-h-55 p-8",
          selected && (expanded ? selectionFill : selection),
          faded && !selected && !expanded && "row-faded",
        )}
      >
        <div className={cn("flex gap-5", indent && "ml-21")}>
          {summary && <span className="w-13 shrink-0" />}
          <div className="min-w-0 flex-1">
            <div className="flex items-start gap-5">
              {row.sequence && (
                <SequenceTag
                  id={summary ? `${titleId}-sequence` : undefined}
                  sequence={row.sequence}
                />
              )}
              <button
                type="button"
                aria-labelledby={label}
                aria-expanded={summary ? expanded : undefined}
                onPointerMove={point}
                onClick={() => onOpen(summary?.url ?? row.url)}
                className="min-w-0 cursor-pointer text-left font-medium"
              >
                <span aria-hidden="true" className={cn("row-target", pressed)} />
                <span id={titleId} className={cn("wrap-anywhere", !wrapTitle && "line-clamp-1")}>
                  <MarkedText text={row.title} />
                </span>
              </button>
              {summary && (
                <span className="ml-auto flex h-21 shrink-0 items-center gap-5">
                  {row.newActivity && <NewDot id={`${titleId}-new`} />}
                  <RowTime id={`${titleId}-time`} time={summary.time} now={now} />
                </span>
              )}
              {summary && (
                <button
                  type="button"
                  aria-label={t("row.details", { title: row.title.text })}
                  aria-expanded={expanded}
                  onPointerMove={point}
                  onClick={() => onToggleDetails?.(id)}
                  className={cn(
                    "row-disclosure rounded-8 text-row-tertiary-text",
                    indent && "ml-21",
                    pressed,
                  )}
                >
                  <span className="flex w-13 items-center justify-center">
                    <ChevronRight
                      aria-hidden
                      className={cn(
                        "size-badge-icon stroke-badge-icon transition-transform duration-fast",
                        expanded && "rotate-90",
                      )}
                    />
                  </span>
                </button>
              )}
            </div>
            {summary && (
              <div hidden={expanded}>
                <RowSummary row={row} id={titleId} expanded={expanded} />
              </div>
            )}
            {(!summary || showReference) && (
              <div id={`${titleId}-reference`} className="flex gap-3 text-11">
                {referenceContent}
              </div>
            )}
          </div>
        </div>
      </div>
      {expanded && (
        <>
          <div
            className={cn(
              "flex items-center gap-5 pr-3 pl-21 text-row-secondary-text",
              indent && "ml-21",
            )}
          >
            <button
              type="button"
              id={`${titleId}-reference`}
              data-selected={selectedPart === reference || undefined}
              onPointerMove={() => onSelect?.(reference)}
              onClick={() => onOpen(row.url)}
              className={cn(
                "flex gap-3 rounded-5 px-5 py-1 text-left text-11",
                pressed,
                selectedPart === reference && selection,
              )}
            >
              {referenceContent}
            </button>
            {row.muted && <MutedMark id={`${titleId}-muted`} />}
          </div>
          <div className={cn("flex flex-col gap-2 pt-8 pr-3 pb-8 pl-21", indent && "ml-21")}>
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
            {row.statusLine && <StatusLine status={row.statusLine} {...lineProps(statusId(id))} />}
          </div>
        </>
      )}
      {showCardRing && (
        <span
          aria-hidden="true"
          data-slot="card-ring"
          className={cn("row-target pointer-events-none", selectionRing)}
        />
      )}
    </div>
  );
}
