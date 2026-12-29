import type * as React from "react";
import { cn } from "@/lib/class-names";

function Input({ className, type, ...props }: React.ComponentProps<"input">) {
  return (
    <input
      type={type}
      data-slot="input"
      className={cn(
        "w-full rounded-8 bg-input-bg px-8 py-5 text-13 text-input-text inset-ring-1 inset-ring-input-border placeholder:text-input-placeholder-text disabled:cursor-not-allowed",
        className,
      )}
      {...props}
    />
  );
}

export { Input };
