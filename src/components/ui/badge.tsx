import { cva, type VariantProps } from "class-variance-authority";
import type * as React from "react";
import { cn } from "@/lib/class-names";

const badgeVariants = cva("inline-flex items-center gap-3 text-11 [&>svg]:size-badge-icon", {
  variants: {
    variant: {
      default: "tabular-nums text-row-secondary-text",
      plain: "font-semibold",
    },
  },
  defaultVariants: { variant: "default" },
});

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
