import { Check, Diff, Eye, MessageSquare, Users } from "lucide-react";
import { useT } from "@/i18n";
import type { ActorLineDto } from "@/ipc/generated/ActorLineDto";
import { cn } from "@/lib/class-names";
import { Badge } from "./ui/badge";

type Props = { line: ActorLineDto };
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

const selectedPill =
  "in-data-selected:bg-action-badge-selected-bg in-data-selected:text-action-badge-selected-text in-data-selected:inset-ring-action-badge-selected-ring";
const selectedColors = {
  approved: selectedPill,
  replied: selectedPill,
  changesRequested:
    "in-data-selected:bg-action-badge-selected-changes-requested-bg in-data-selected:text-action-badge-selected-changes-requested-text in-data-selected:inset-ring-action-badge-selected-changes-requested-ring",
  reviewRequested: "in-data-selected:text-action-badge-selected-text",
};

export function ActionBadge({ line }: Props) {
  const t = useT();
  const { action, reviewRequestTarget, unansweredComments } = line;
  const kind = reviewRequestTarget === "team" ? "teamRequest" : action;
  const Icon = icons[kind];
  return (
    <Badge
      variant={action === "reviewRequested" ? "plain" : "pill"}
      className={cn("min-w-0", colors[kind], selectedColors[action])}
    >
      <Icon aria-hidden />
      {t(labels[kind], { count: unansweredComments })}
    </Badge>
  );
}
