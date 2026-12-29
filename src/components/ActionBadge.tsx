import { Check, Diff, Eye, MessageSquare, Users } from "lucide-react";
import { useT } from "@/i18n";
import type { ActionDto } from "@/ipc/generated/ActionDto";
import type { ReviewRequestTargetDto } from "@/ipc/generated/ReviewRequestTargetDto";
import { cn } from "@/lib/class-names";
import { selectedBadge } from "./listStyles";
import { Badge } from "./ui/badge";

type Props = {
  action: ActionDto;
  count: number;
  look: "pill" | "plain";
  selected: boolean;
  reviewRequestTarget: ReviewRequestTargetDto | null;
};
const icons = {
  approved: Check,
  reviewRequested: Eye,
  teamRequest: Users,
  replied: MessageSquare,
  changesRequested: Diff,
};
const colors = {
  approved:
    "bg-action-badge-approved-bg text-action-badge-approved-text inset-ring-action-badge-approved-ring",
  changesRequested:
    "bg-action-badge-changes-requested-bg text-action-badge-changes-requested-text inset-ring-action-badge-changes-requested-ring",
  replied:
    "bg-action-badge-replied-bg text-action-badge-replied-text inset-ring-action-badge-replied-ring",
  reviewRequested: "text-action-badge-review-requested-text",
  teamRequest: "text-row-secondary-text",
};
const labels = {
  approved: "action.approved",
  changesRequested: "action.changes_requested",
  replied: "action.replied",
  reviewRequested: "action.review_requested",
  teamRequest: "action.team_request",
} as const;

export function ActionBadge({ action, count, look, selected, reviewRequestTarget }: Props) {
  const t = useT();
  const kind = reviewRequestTarget === "team" ? "teamRequest" : action;
  const Icon = icons[kind];
  let color: string = colors[kind];
  if (selected && action === "changesRequested") {
    color =
      "bg-action-badge-selected-changes-requested-bg text-action-badge-selected-changes-requested-text inset-ring-action-badge-selected-changes-requested-ring";
  } else if (selected && look === "plain") {
    color = "text-action-badge-selected-text";
  } else if (selected) {
    color = selectedBadge;
  }
  return (
    <Badge variant={look} className={cn("shrink-0 whitespace-nowrap", color)}>
      <Icon aria-hidden />
      {t(labels[kind], { count })}
    </Badge>
  );
}
