import { CircleCheck, CircleX, Clock } from "lucide-react";
import type { ReactNode } from "react";
import { type Translator, useT } from "@/i18n";
import type { BlockerDto } from "@/ipc/generated/BlockerDto";
import type { StatusLineDto } from "@/ipc/generated/StatusLineDto";
import { cn } from "@/lib/class-names";
import { pressed, selection } from "./listStyles";
import { joinMessages, messageSlots } from "./messageSlots";

type Props = {
  status: StatusLineDto;
  selected: boolean | "row";
  onOpen: (url: string) => void;
  onSelect?: () => void;
};
const icons = { ready: CircleCheck, blocked: CircleX, waiting: Clock };
const colors = {
  ready: "bg-status-line-ready-bg text-status-line-ready-text",
  blocked: "bg-status-line-blocked-bg text-status-line-blocked-text",
  waiting: "text-status-line-waiting-text",
};
const waits = {
  moreApprovalsNeeded: "status.wait.more_approvals_needed",
  checksRunning: "status.wait.checks_running",
  draft: "status.wait.draft",
  computing: "status.wait.computing",
  unknown: "status.wait.unknown",
} as const;

function blockerText(blocker: BlockerDto, t: Translator, detail: string) {
  switch (blocker.kind) {
    case "conflict":
      return t("status.blocker.conflict");
    case "behindBase":
      return t("status.blocker.behind_base");
    case "failedChecks": {
      const { checks } = blocker;
      const names = checks
        .slice(0, 3)
        .map((check) => check.name)
        .reduce((first, next) => t("status.check_names", { first, next }));
      return messageSlots(t("status.blocker.failed_checks"), {
        "{names}": (
          <span key="names" className={detail}>
            {checks.length > 3
              ? t("status.more_checks", { names, count: checks.length - 3 })
              : names}
          </span>
        ),
      });
    }
  }
}
export function StatusLine({ status: { readiness, url }, selected, onOpen, onSelect }: Props) {
  const t = useT();
  const detail = cn(
    "font-normal",
    selected ? "text-row-selected-secondary-text" : "text-status-line-detail-text",
  );
  const { kind } = readiness;
  const Icon = icons[kind];
  let color: string = colors[kind];
  if (selected === "row") {
    color =
      "bg-status-line-selected-bg text-status-line-selected-text inset-ring-1 inset-ring-status-line-selected-ring";
  } else if (selected) {
    color = selection;
  }
  let parts: ReactNode[];
  switch (readiness.kind) {
    case "ready":
      parts = [t("status.ready")];
      if (readiness.nonRequiredCheckFailed)
        parts.push(
          <span key="note" className={detail}>
            {t("status.non_required_check_failed")}
          </span>,
        );
      break;
    case "blocked":
      parts = readiness.blockers.map((blocker) => blockerText(blocker, t, detail));
      break;
    case "waiting":
      parts = readiness.reasons.map((reason) => t(waits[reason.kind]));
      break;
  }
  return (
    <button
      type="button"
      data-selected={selected === true || undefined}
      onClick={() => onOpen(url)}
      onPointerMove={onSelect}
      className={cn(
        "relative -mx-5 flex items-center gap-5 rounded-5 py-2 pr-8 pl-5 text-left",
        pressed,
        kind === "ready" ? "text-13" : "text-11",
        kind !== "waiting" && "font-semibold",
        color,
      )}
    >
      <Icon className="size-13 shrink-0" aria-hidden />
      <span className="wrap-anywhere">{joinMessages(t("status.join"), parts)}</span>
    </button>
  );
}
