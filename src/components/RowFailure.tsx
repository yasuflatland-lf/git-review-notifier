import type { ReactNode } from "react";

export function RowFailure({ children }: { children: ReactNode }) {
  return (
    <p role="alert" className="px-13 pb-3 text-right text-11 text-status-line-blocked-text">
      {children}
    </p>
  );
}
