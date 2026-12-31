import type { ReactNode } from "react";

type Props = { id?: string; announce?: boolean; children: ReactNode };

export function FailureText({ id, announce = true, children }: Props) {
  return (
    <p id={id} role={announce ? "alert" : undefined} className="text-11 text-failure-text">
      {children}
    </p>
  );
}
