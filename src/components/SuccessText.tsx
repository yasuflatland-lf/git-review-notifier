import { Check } from "lucide-react";
import type { ReactNode } from "react";

/** Stays mounted while empty, because a screen reader only announces changes to a region it knows. */
export function SuccessText({ children }: { children?: ReactNode }) {
  return (
    <span
      role="status"
      className="inline-flex items-center gap-3 text-11 font-semibold text-success-text [&>svg]:size-13"
    >
      {children != null && (
        <>
          <Check aria-hidden />
          {children}
        </>
      )}
    </span>
  );
}
