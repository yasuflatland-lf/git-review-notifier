import { Slider as SliderPrimitive } from "radix-ui";
import type * as React from "react";
import { cn } from "@/lib/class-names";

function Slider({
  className,
  "aria-labelledby": labelledBy,
  ...props
}: React.ComponentProps<typeof SliderPrimitive.Root>) {
  return (
    <SliderPrimitive.Root
      data-slot="slider"
      className={cn("relative flex h-21 shrink-0 touch-none select-none items-center", className)}
      {...props}
    >
      <SliderPrimitive.Track
        data-slot="slider-track"
        className="relative h-3 grow overflow-hidden rounded-full bg-slider-bg inset-ring-1 inset-ring-slider-border"
      >
        <SliderPrimitive.Range
          data-slot="slider-range"
          className="absolute h-full bg-slider-range-bg"
        />
      </SliderPrimitive.Track>
      <SliderPrimitive.Thumb
        data-slot="slider-thumb"
        aria-labelledby={labelledBy}
        className="block size-13 rounded-full bg-slider-thumb-bg shadow-switch-thumb"
      />
    </SliderPrimitive.Root>
  );
}

export { Slider };
