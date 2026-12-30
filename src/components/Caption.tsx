import type { ReactNode } from "react";
import { cn } from "@/lib/class-names";

type Props = {
  as?: "p" | "div" | "span" | "small" | "code" | "h3";
  weight?: "regular" | "medium";
  id?: string;
  className?: string;
  children: ReactNode;
};

export function Caption({ as: Element = "p", weight = "regular", id, className, children }: Props) {
  return (
    <Element
      id={id}
      className={cn(
        "text-11 text-row-secondary-text",
        weight === "medium" ? "font-medium" : "font-normal",
        className,
      )}
    >
      {children}
    </Element>
  );
}
