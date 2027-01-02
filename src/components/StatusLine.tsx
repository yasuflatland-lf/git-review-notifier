import { CircleCheck, CircleX, Clock } from "lucide-react";
import type { ReactNode } from "react";
import { type Translator, useT } from "@/i18n";
import type { BlockerDto } from "@/ipc/generated/BlockerDto";
import type { StatusLineDto } from "@/ipc/generated/StatusLineDto";
import { cn } from "@/lib/class-names";
import { pressed, selection } from "./listStyles";
import { joinMessages, joinWith, messageSlots } from "./messageSlots";

type Props = {
  status: StatusLineDto;
  selected: boolean;
  onOpen: (url: string) => void;
  onSelect?: () => void;
};
const icons = { ready: CircleCheck, blocked: CircleX, waiting: Clock };
const colors = {
  ready: "text-status-line-ready-icon",
  blocked: "text-status-line-blocked-icon",
  waiting: "text-status-line-waiting-icon",
};
const waits = {
  moreApprovalsNeeded: "status.wait.more_approvals_needed",
  checksRunning: "status.wait.checks_running",
  draft: "status.wait.draft",
  computing: "status.wait.computing",
  unknown: "status.wait.unknown",
} as const;

const detail = "font-normal text-status-line-detail-text";

function shortBlocker(blocker: BlockerDto, t: Translator) {
  switch (blocker.kind) {
    case "conflict":
      return t("status.blocker.conflict");
    case "behindBase":
      return t("status.blocker.behind_base");
    case "failedChecks":
      return t("status.blocker.failed_checks_short");
  }
}

export function BlockerMark({ blockers, id }: { blockers: BlockerDto[]; id: string }) {
  const t = useT();
  const label = joinWith(
    blockers.map((b) => shortBlocker(b, t)),
    (first, next) => t("status.join", { first, next }),
  );
  return (
    label && (
      <CircleX
        id={id}
        role="img"
        aria-label={label}
        className={cn("size-badge-icon stroke-badge-icon shrink-0", colors.blocked)}
      />
    )
  );
}

function blockerText(blocker: BlockerDto, t: Translator, short: boolean) {
  if (short || blocker.kind !== "failedChecks") return shortBlocker(blocker, t);
  const names =
    joinWith(blocker.names, (first, next) => t("status.check_names", { first, next })) ?? "";
  return messageSlots(t("status.blocker.failed_checks"), {
    "{names}": (
      <span key="names" className={detail}>
        {blocker.more > 0 ? t("status.more_checks", { names, count: blocker.more }) : names}
      </span>
    ),
  });
}
export function StatusLabel({
  readiness,
  summaryId,
}: {
  readiness: StatusLineDto["readiness"];
  summaryId?: string;
}) {
  const t = useT();
  const { kind } = readiness;
  const Icon = icons[kind];
  let parts: ReactNode[];
  switch (readiness.kind) {
    case "ready":
      parts = [t("status.ready")];
      if (!summaryId && readiness.nonRequiredCheckFailed)
        parts.push(
          <span key="note" className={detail}>
            {t("status.non_required_check_failed")}
          </span>,
        );
      break;
    case "blocked":
      parts = readiness.blockers.map((blocker) => blockerText(blocker, t, !!summaryId));
      break;
    case "waiting":
      parts = readiness.reasons.map((reason) => t(waits[reason.kind]));
      break;
  }
  const icon = (
    <Icon
      className={cn(
        "shrink-0",
        summaryId ? "size-badge-icon stroke-badge-icon" : "size-13",
        colors[kind],
      )}
      aria-hidden
    />
  );
  return (
    <>
      {summaryId ? icon : <span className="flex w-21 shrink-0 justify-center">{icon}</span>}
      <span
        id={summaryId}
        className={cn(
          "font-normal",
          summaryId ? "truncate text-row-secondary-text" : "wrap-anywhere text-row-primary-text",
        )}
      >
        {joinMessages(t("status.join"), parts)}
      </span>
    </>
  );
}
export function StatusLine({ status: { readiness, url }, selected, onOpen, onSelect }: Props) {
  return (
    <button
      type="button"
      data-selected={selected || undefined}
      onClick={() => onOpen(url)}
      onPointerMove={onSelect}
      className={cn(
        "relative flex items-center gap-8 rounded-5 px-5 py-2 text-left text-11",
        pressed,
        selected && selection,
      )}
    >
      <StatusLabel readiness={readiness} />
    </button>
  );
}
