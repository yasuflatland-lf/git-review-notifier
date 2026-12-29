import { ChevronDown, ChevronRight } from "lucide-react";
import type { ReactNode } from "react";
import { cn } from "@/lib/class-names";
import { countBadge, heading, pressed, selection } from "./listStyles";
import { MutedMark } from "./MutedMark";
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "./ui/collapsible";

type Props = {
  name: string;
  count: number;
  collapsed: boolean;
  muted: boolean;
  selected: boolean;
  onToggle: () => void;
  onSelect?: () => void;
  children: ReactNode;
};
export function SectionHeader({
  name,
  count,
  collapsed,
  muted,
  selected,
  onToggle,
  onSelect,
  children,
}: Props) {
  const Chevron = collapsed ? ChevronRight : ChevronDown;
  return (
    <Collapsible open={!collapsed} onOpenChange={onToggle}>
      <h2 className="sticky top-0 z-10 bg-section-header-bg backdrop-blur-21 pt-5 pb-3">
        <CollapsibleTrigger
          data-selected={selected || undefined}
          onPointerMove={onSelect}
          className={cn(
            heading,
            pressed,
            "rounded-5 py-3 text-11",
            selected ? selection : "text-row-secondary-text",
          )}
        >
          <Chevron aria-hidden className="size-13 shrink-0" />
          <span className="flex-1 truncate">{name}</span>{" "}
          {muted && (
            <>
              <MutedMark />{" "}
            </>
          )}
          <span className={countBadge(selected)}>{count}</span>
        </CollapsibleTrigger>
      </h2>
      <CollapsibleContent className="space-y-3">{children}</CollapsibleContent>
    </Collapsible>
  );
}
