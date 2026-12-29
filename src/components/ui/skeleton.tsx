import type * as React from "react";
import { cn } from "@/lib/class-names";

function Skeleton({ className, ...props }: React.ComponentProps<"div">) {
  return (
    <div data-slot="skeleton" className={cn("rounded-5 bg-skeleton-bg", className)} {...props} />
  );
}

export { Skeleton };
