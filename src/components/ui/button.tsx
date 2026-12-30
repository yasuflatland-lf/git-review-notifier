import { cva, type VariantProps } from "class-variance-authority";
import { Slot } from "radix-ui";
import type * as React from "react";
import { cn } from "@/lib/class-names";

const ghostStates =
  "not-disabled:hover:bg-button-bg not-disabled:hover:text-button-text not-disabled:active:bg-button-pressed-bg not-disabled:active:text-button-text";
const ghost = `text-button-ghost-text ${ghostStates}`;
const primary =
  "bg-button-primary-bg text-button-primary-text not-disabled:active:inset-ring-1 not-disabled:active:inset-ring-button-pressed-ring";

const buttonVariants = cva(
  [
    "inline-flex shrink-0 items-center justify-center gap-5 rounded-5 text-11 font-medium disabled:cursor-not-allowed",
    "data-selected:bg-row-selected-bg data-selected:text-row-selected-text data-selected:inset-ring-1 data-selected:inset-ring-row-selection-ring",
    "data-selected:not-disabled:hover:not-active:bg-row-selected-bg data-selected:not-disabled:hover:text-row-selected-text",
  ],
  {
    variants: {
      variant: {
        default:
          "bg-button-bg text-button-text inset-ring-1 inset-ring-button-border not-disabled:hover:bg-button-hover-bg not-disabled:active:bg-button-pressed-bg",
        ghost,
        primary,
        nav: "min-h-34 justify-start gap-8 rounded-8 px-8 py-3 text-13 [&>svg]:size-13",
        row: `w-full justify-start p-0 -outline-offset-2 font-mono text-13 text-row-primary-text [&>svg]:size-13 ${ghostStates}`,
        handle: `${ghost} size-21 touch-none cursor-grab not-disabled:active:cursor-grabbing [&>svg]:size-13`,
        link: `${ghost} self-start px-1 py-3 underline [&>svg]:size-13`,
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
  const fixedSize =
    variant === "nav" || variant === "row" || variant === "handle" || variant === "link";

  return (
    <Comp
      data-slot="button"
      data-variant={variant}
      data-size={fixedSize ? undefined : size}
      className={cn(
        buttonVariants({ variant, size: fixedSize ? null : size }),
        variant === "nav" &&
          (props["aria-current"] === "page"
            ? `${primary} font-semibold inset-ring-1 inset-ring-row-selection-ring`
            : `${ghostStates} text-row-primary-text [&>svg]:text-row-secondary-text`),
        className,
      )}
      {...props}
    />
  );
}

export { Button };
