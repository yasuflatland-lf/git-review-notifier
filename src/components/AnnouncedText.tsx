import type { LucideIcon } from "lucide-react";
import type { ReactNode } from "react";
import { cn } from "@/lib/class-names";

type Props = {
  icon: LucideIcon;
  className?: string;
  children?: ReactNode;
};

/** Stays mounted while empty, because a screen reader only announces changes to a region it knows. */
export function AnnouncedText({ icon: Icon, className, children }: Props) {
  return (
    <span
      role="status"
      className={cn(
        "inline-flex items-center gap-3 text-11 font-semibold [&>svg]:size-13",
        className,
      )}
    >
      {children != null && (
        <>
          <Icon aria-hidden />
          {children}
        </>
      )}
    </span>
  );
}
