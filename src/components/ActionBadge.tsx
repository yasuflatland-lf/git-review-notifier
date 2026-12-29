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
};

export function ActionBadge({ action, count, look, selected, reviewRequestTarget }: Props) {
  const t = useT();
  const team = reviewRequestTarget === "team";
  const Icon = team ? Users : icons[action];
  const label = {
    approved: "action.approved",
    changesRequested: "action.changes_requested",
    replied: "action.replied",
    reviewRequested: team ? "action.team_request" : "action.review_requested",
  } as const;
  let color = team ? "text-row-secondary-text" : colors[action];
  if (selected) {
    color = look === "plain" ? "text-action-badge-selected-text" : selectedBadge;
    if (action === "changesRequested") {
      color =
        "bg-action-badge-selected-changes-requested-bg text-action-badge-selected-changes-requested-text inset-ring-action-badge-selected-changes-requested-ring";
    }
  }
  return (
    <Badge variant={look} className={cn("shrink-0 whitespace-nowrap", color)}>
      <Icon aria-hidden />
      {t(label[action], { count })}
    </Badge>
  );
}
