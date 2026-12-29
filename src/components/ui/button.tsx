import { cva, type VariantProps } from "class-variance-authority";
import { Slot } from "radix-ui";
import type * as React from "react";
import { cn } from "@/lib/class-names";

const buttonVariants = cva(
  "inline-flex shrink-0 items-center justify-center gap-5 rounded-5 text-11 font-medium disabled:cursor-not-allowed",
  {
    variants: {
      variant: {
        default:
          "bg-button-bg text-button-text inset-ring-1 inset-ring-button-border not-disabled:hover:bg-button-hover-bg not-disabled:active:bg-button-pressed-bg",
        ghost:
          "text-button-ghost-text not-disabled:hover:bg-button-bg not-disabled:hover:text-button-text not-disabled:active:bg-button-pressed-bg not-disabled:active:text-button-text",
        primary:
          "bg-button-primary-bg text-button-primary-text not-disabled:active:inset-ring-1 not-disabled:active:inset-ring-button-pressed-ring",
      },
      size: {
        default: "px-13 py-3 [&>svg]:size-13",
        sm: "px-8 py-3 [&>svg]:size-13",
        icon: "size-21 [&>svg]:size-13",
        "icon-lg": "size-34 rounded-8 [&>svg]:size-21",
      },
    },
    defaultVariants: { variant: "default", size: "default" },
  },
);

function Button({
  className,
  variant = "default",
  size = "default",
  asChild = false,
  ...props
}: React.ComponentProps<"button"> &
  VariantProps<typeof buttonVariants> & {
    asChild?: boolean;
  }) {
  const Comp = asChild ? Slot.Root : "button";

  return (
    <Comp
      data-slot="button"
      data-variant={variant}
      data-size={size}
      className={cn(buttonVariants({ variant, size }), className)}
      {...props}
    />
  );
}

export { Button, buttonVariants };
