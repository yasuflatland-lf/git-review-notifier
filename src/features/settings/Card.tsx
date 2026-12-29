import type { ReactNode } from "react";

export function Card({ children }: { children: ReactNode }) {
  return (
    <div className="divide-y divide-panel-separator overflow-hidden rounded-8 border border-panel-separator bg-row-soft-bg">
      {children}
    </div>
  );
}
