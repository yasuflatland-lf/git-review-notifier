import { cva, type VariantProps } from "class-variance-authority";
import type * as React from "react";
import { cn } from "@/lib/class-names";

const alertVariants = cva("flex w-full items-start gap-8 rounded-8 p-8 text-11 [&>svg]:size-13", {
  variants: {
    variant: {
      default: "bg-alert-bg text-alert-text",
      destructive: "bg-alert-failure-bg text-alert-failure-text",
    },
  },
  defaultVariants: { variant: "default" },
});

function Alert({
  className,
  variant,
  ...props
}: React.ComponentProps<"div"> & VariantProps<typeof alertVariants>) {
  return (
    <div
      data-slot="alert"
      role="alert"
      className={cn(alertVariants({ variant }), className)}
      {...props}
    />
  );
}

function AlertTitle({ className, ...props }: React.ComponentProps<"div">) {
  return <div data-slot="alert-title" className={cn("font-medium", className)} {...props} />;
}

function AlertDescription({ className, ...props }: React.ComponentProps<"div">) {
  return <div data-slot="alert-description" className={cn("flex-1", className)} {...props} />;
}

function AlertAction({ className, ...props }: React.ComponentProps<"div">) {
  return <div data-slot="alert-action" className={cn("ml-auto", className)} {...props} />;
}

export { Alert, AlertAction, AlertDescription, AlertTitle };
