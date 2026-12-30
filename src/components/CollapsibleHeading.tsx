import { ChevronDown, ChevronRight } from "lucide-react";
import type { ReactNode } from "react";
import { cn } from "@/lib/class-names";
import { pressed, selection } from "./listStyles";
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "./ui/collapsible";

type Props = {
  variant: "section" | "group";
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

const heading = "flex w-full items-center gap-5 px-8 text-left font-semibold";
function countBadge() {
  return cn(
    "min-w-21 shrink-0 rounded-13 px-5 text-center text-11 font-normal tabular-nums",
    "bg-count-pill-bg text-count-pill-text",
    "in-data-selected:bg-count-pill-selected-bg in-data-selected:text-count-pill-selected-text in-data-selected:inset-ring-1 in-data-selected:inset-ring-count-pill-selected-ring",
  );
}

export function CollapsibleHeading({
  variant,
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
      <Heading
        className={
          section ? "sticky top-0 z-10 bg-section-header-bg backdrop-blur-21 pt-5 pb-3" : undefined
        }
      >
        <CollapsibleTrigger
          data-selected={selected || undefined}
          onPointerMove={onSelect}
          className={cn(
            heading,
            pressed,
            section
              ? "rounded-5 py-3 text-11 text-row-secondary-text"
              : "rounded-8 py-5 text-13 text-row-primary-text",
            selected && selection,
          )}
        >
          <Chevron aria-hidden className="size-13 shrink-0" />
          <span className={section ? "flex-1 truncate" : "truncate tabular-nums"}>{label}</span>{" "}
          {beforeCount}
          {beforeCount != null && " "}
          {count !== undefined && (
            <span data-slot="count" className={countBadge()}>
              {count}
            </span>
          )}
          {afterCount != null && " "}
          {afterCount}
        </CollapsibleTrigger>
      </Heading>
      <CollapsibleContent className="space-y-3">{children}</CollapsibleContent>
    </Collapsible>
  );
}
