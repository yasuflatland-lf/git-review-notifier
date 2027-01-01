import { ChevronDown, ChevronRight } from "lucide-react";
import type { ReactNode } from "react";
import { cn } from "@/lib/class-names";
import { pressed, selection } from "./listStyles";
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "./ui/collapsible";

type Props = {
  variant: "section" | "group";
  beforeLabel?: ReactNode;
  label: ReactNode;
  count?: number;
  beforeCount?: ReactNode;
  afterCount?: ReactNode;
  collapsed: boolean;
  selected: boolean;
  onToggle: () => void;
  onSelect?: () => void;
  children: ReactNode;
};

export function CollapsibleHeading({
  variant,
  beforeLabel,
  label,
  count,
  beforeCount,
  afterCount,
  collapsed,
  selected,
  onToggle,
  onSelect,
  children,
}: Props) {
  const section = variant === "section";
  const Heading = section ? "h2" : "h3";
  const Chevron = collapsed ? ChevronRight : ChevronDown;
  return (
    <Collapsible open={!collapsed} onOpenChange={onToggle}>
      <Heading className={section ? "sticky top-0 z-10 bg-section-header-bg" : undefined}>
        <CollapsibleTrigger
          data-selected={selected || undefined}
          onPointerMove={onSelect}
          className={cn(
            "flex min-h-34 w-full items-center gap-5 px-8 text-left text-13 text-row-primary-text",
            pressed,
            section ? "border-t border-panel-separator font-bold" : "rounded-8 font-semibold",
            selected && selection,
          )}
        >
          <Chevron aria-hidden className="size-13 shrink-0" />
          {beforeLabel}
          {beforeLabel != null && " "}
          <span className={section ? "flex-1 truncate" : "truncate tabular-nums"}>{label}</span>{" "}
          {beforeCount}
          {beforeCount != null && " "}
          {count !== undefined && (
            <span
              data-slot="count"
              className="shrink-0 font-medium tabular-nums text-row-secondary-text"
            >
              {count}
            </span>
          )}
          {afterCount != null && " "}
          {afterCount}
        </CollapsibleTrigger>
      </Heading>
      <CollapsibleContent>{children}</CollapsibleContent>
    </Collapsible>
  );
}
