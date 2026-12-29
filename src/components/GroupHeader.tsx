import { ChevronDown, ChevronRight } from "lucide-react";
import type { ReactNode } from "react";
import type { RepositoryNameDto } from "@/ipc/generated/RepositoryNameDto";
import { cn } from "@/lib/class-names";
import { countBadge, heading, pressed, selection } from "./listStyles";
import { repositoryName } from "./rowIds";
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "./ui/collapsible";

type Props = {
  groupKey: string;
  count?: number;
  repository: RepositoryNameDto | null;
  collapsed: boolean;
  selected: boolean;
  onToggle: () => void;
  onSelect?: () => void;
  children: ReactNode;
};
export function GroupHeader({
  groupKey,
  count,
  repository,
  collapsed,
  selected,
  onToggle,
  onSelect,
  children,
}: Props) {
  const Chevron = collapsed ? ChevronRight : ChevronDown;
  return (
    <Collapsible open={!collapsed} onOpenChange={onToggle}>
      <h3>
        <CollapsibleTrigger
          data-selected={selected || undefined}
          onPointerMove={onSelect}
          className={cn(
            heading,
            pressed,
            "rounded-8 py-5 text-13",
            selected ? selection : "text-row-primary-text",
          )}
        >
          <Chevron aria-hidden className="size-13 shrink-0" />
          <span className="truncate tabular-nums">{groupKey}</span>{" "}
          {count !== undefined && <span className={countBadge(selected)}>{count}</span>}{" "}
          {repository && (
            <span
              className={cn(
                "ml-auto truncate text-11 font-normal",
                selected ? "text-row-selected-secondary-text" : "text-row-faint-text",
              )}
            >
              {repositoryName(repository)}
            </span>
          )}
        </CollapsibleTrigger>
      </h3>
      <CollapsibleContent className="space-y-3">{children}</CollapsibleContent>
    </Collapsible>
  );
}
