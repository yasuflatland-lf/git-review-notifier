import type { ReactNode } from "react";

export function RowIcon({ children }: { children: ReactNode }) {
  return (
    <span aria-hidden className="shrink-0 text-row-secondary-text [&>svg]:size-13">
      {children}
    </span>
  );
}
