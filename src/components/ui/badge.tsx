import { cva, type VariantProps } from "class-variance-authority";
import type * as React from "react";
import { cn } from "@/lib/class-names";

const badgeVariants = cva(
  "inline-flex items-center gap-3 text-11 [&>svg]:size-badge-icon [&>svg]:stroke-badge-icon",
  {
    variants: {
      variant: {
        default: "tabular-nums text-row-secondary-text",
        plain: "font-normal text-row-secondary-text",
        tag: "max-w-full min-h-tag whitespace-nowrap rounded-13 border border-tag-border font-normal text-tag-text [&>svg]:shrink-0",
      },
    },
    defaultVariants: { variant: "default" },
  },
);

function Badge({
  className,
  variant = "default",
  ...props
}: React.ComponentProps<"span"> & VariantProps<typeof badgeVariants>) {
  return (
    <span
      data-slot="badge"
      data-variant={variant}
      className={cn(badgeVariants({ variant }), className)}
      {...props}
    />
  );
}

export { Badge };
