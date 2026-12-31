import type { ReactNode } from "react";
import { FailureText } from "./FailureText";

export function RowFailure({ children }: { children: ReactNode }) {
  return (
    <div className="px-13 pb-3 text-right">
      <FailureText>{children}</FailureText>
    </div>
  );
}
