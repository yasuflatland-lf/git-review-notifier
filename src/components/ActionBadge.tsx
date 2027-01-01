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
  approved: "text-action-badge-approved-text",
  changesRequested: "text-action-badge-changes-requested-text",
  replied: "text-action-badge-replied-text",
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

export function ActionBadge({ line }: Props) {
  const t = useT();
  const { activity } = line;
  const kind =
    activity.kind === "reviewRequested" && activity.from === "team" ? "teamRequest" : activity.kind;
  const count = activity.kind === "replied" ? activity.unansweredComments : 0;
  const Icon = icons[kind];
  return (
    <Badge variant="plain" className={cn("min-w-0", colors[kind])}>
      <Icon aria-hidden />
      {t(labels[kind], { count })}
    </Badge>
  );
}
