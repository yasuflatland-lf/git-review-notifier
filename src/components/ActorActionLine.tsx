import { useId } from "react";
import { formatRelativeTime, useT } from "@/i18n";
import type { ActorLineDto } from "@/ipc/generated/ActorLineDto";
import { cn } from "@/lib/class-names";
import { ActionBadge } from "./ActionBadge";
import { pressed, selection } from "./listStyles";
import { MarkedText } from "./MarkedText";
import { joinMessages } from "./messageSlots";
import { Avatar, AvatarFallback, AvatarImage } from "./ui/avatar";

type Props = {
  line: ActorLineDto;
  selected: boolean | "row";
  titleId: string;
  now: number;
  onOpen: (url: string) => void;
  onSelect?: () => void;
};

export function ActorActionLine({ line, selected, titleId, now, onOpen, onSelect }: Props) {
  const t = useT();
  const id = useId();
  const { actors, action, excerpt } = line;
  const names = actors.map((actor) => <MarkedText key={actor.login} text={actor.name} />);
  return (
    <button
      type="button"
      aria-labelledby={`${id}-actor ${id}-action ${titleId} ${id}-time`}
      aria-describedby={excerpt ? `${id}-excerpt` : undefined}
      data-selected={selected === true || undefined}
      onClick={() => onOpen(line.url)}
      onPointerMove={onSelect}
      className={cn(
        "relative flex min-w-0 flex-wrap items-center gap-x-8 rounded-5 px-5 py-2 text-left text-13",
        pressed,
        selected === true && selection,
      )}
    >
      <span
        aria-hidden="true"
        className={cn(
          "flex -space-x-8 *:not-first:ring-2",
          selected ? "*:not-first:ring-row-selected-bg" : "*:not-first:ring-avatar-ring",
        )}
      >
        {actors.map((actor) => (
          <Avatar key={actor.login}>
            <AvatarImage src={actor.avatarUrl} alt="" />
            <AvatarFallback
              className={selected ? "bg-avatar-selected-bg text-row-selected-text" : undefined}
            >
              {actor.login.slice(0, 2).toUpperCase()}
            </AvatarFallback>
          </Avatar>
        ))}
      </span>
      <span id={`${id}-actor`} className="wrap-anywhere font-medium">
        {joinMessages(t("row.approvers"), names)}
      </span>
      <span id={`${id}-action`} className="flex min-w-0">
        <ActionBadge
          action={action}
          count={line.unansweredComments}
          look={action === "reviewRequested" ? "plain" : "pill"}
          selected={!!selected}
          reviewRequestTarget={line.reviewRequestTarget}
        />
      </span>
      {excerpt && (
        <span
          id={`${id}-excerpt`}
          className={cn(
            "flex-1 truncate text-11",
            selected ? "text-row-selected-secondary-text" : "text-row-secondary-text",
          )}
        >
          {excerpt}
        </span>
      )}
      <span
        id={`${id}-time`}
        className={cn(
          "ml-auto shrink-0 whitespace-nowrap text-11 tabular-nums",
          selected ? "text-row-selected-secondary-text" : "text-row-faint-text",
        )}
      >
        {formatRelativeTime(line.time, now, t)}
      </span>
    </button>
  );
}
