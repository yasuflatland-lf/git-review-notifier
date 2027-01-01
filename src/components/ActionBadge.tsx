import { Check, Diff, Eye, MessageSquare, Users } from "lucide-react";
import { useT } from "@/i18n";
import type { ActorLineDto } from "@/ipc/generated/ActorLineDto";
import type { RowSignalDto } from "@/ipc/generated/RowSignalDto";
import { cn } from "@/lib/class-names";
import { Badge } from "./ui/badge";

type Props =
  { line: ActorLineDto } | { signal: Exclude<RowSignalDto, { kind: "status" }>; id: string };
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

export function ActionBadge(props: Props) {
  const t = useT();
  const activity = "line" in props ? props.line.activity : props.signal;
  const kind =
    activity.kind === "reviewRequested" && activity.from === "team" ? "teamRequest" : activity.kind;
  const count = activity.kind === "replied" ? activity.unansweredComments : 0;
  const Icon = icons[kind];
  const label = t(labels[kind], { count });
  return (
    <Badge variant="plain" className={cn("min-w-0", colors[kind])}>
      <Icon aria-hidden className="shrink-0" />
      {"id" in props ? (
        <span id={props.id} className="truncate">
          {label}
        </span>
      ) : (
        label
      )}
    </Badge>
  );
}
