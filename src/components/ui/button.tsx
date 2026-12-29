import { cva, type VariantProps } from "class-variance-authority";
import { Slot } from "radix-ui";
import type * as React from "react";
import { cn } from "@/lib/class-names";

const buttonVariants = cva(
  "inline-flex shrink-0 items-center justify-center gap-5 rounded-5 text-11 font-medium disabled:cursor-not-allowed active:inset-ring-1 active:inset-ring-button-pressed-ring",
  {
    variants: {
      variant: {
        default:
          "bg-button-bg text-button-text inset-ring-1 inset-ring-button-border hover:bg-button-hover-bg",
        ghost: "text-button-ghost-text hover:bg-button-bg hover:text-button-text",
        primary: "bg-button-primary-bg text-button-primary-text",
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
      className={cn(buttonVariants({ variant, size, className }))}
      {...props}
    />
  );
}

export { Button, buttonVariants };
