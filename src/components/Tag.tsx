import type { JSX, ReactNode } from "react";
import { cn } from "@/lib/class-names";
import { Badge } from "./ui/badge";

/** A bordered pill that frames one fact. It frames what it is given and knows nothing about actions or statuses. */
export function Tag(props: {
  children: ReactNode;
  /** The content is one icon with no label. The padding is narrower. */
  iconOnly?: boolean;
  /** The tag may give up width. Without it the tag keeps its full width. */
  shrink?: boolean;
  id?: string;
  className?: string;
}): JSX.Element {
  return (
    <Badge
      variant="tag"
      data-slot="tag"
      id={props.id}
      className={cn(
        props.iconOnly ? "px-5" : "px-8",
        props.shrink ? "min-w-0" : "shrink-0",
        props.className,
      )}
    >
      {props.children}
    </Badge>
  );
}
