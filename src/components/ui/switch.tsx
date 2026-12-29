import { Switch as SwitchPrimitive } from "radix-ui";
import type * as React from "react";
import { cn } from "@/lib/class-names";

function Switch({ className, ...props }: React.ComponentProps<typeof SwitchPrimitive.Root>) {
  return (
    <SwitchPrimitive.Root
      data-slot="switch"
      className={cn(
        "inline-flex h-21 w-34 shrink-0 rounded-13 bg-switch-bg p-3 inset-ring-1 inset-ring-switch-border data-[state=checked]:bg-switch-checked-bg data-[state=checked]:inset-ring-0 disabled:cursor-not-allowed",
        className,
      )}
      {...props}
    >
      <SwitchPrimitive.Thumb
        data-slot="switch-thumb"
        className="aspect-square h-full rounded-full bg-switch-thumb-bg shadow-switch-thumb transition-transform duration-fast data-[state=checked]:translate-x-13"
      />
    </SwitchPrimitive.Root>
  );
}

export { Switch };
