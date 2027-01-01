import type { ReactNode } from "react";
import { cn } from "@/lib/class-names";
import { Caption } from "./Caption";
import { RowIcon } from "./RowIcon";

type Props = {
  label: ReactNode;
  labelId?: string;
  description?: ReactNode;
  descriptionId?: string;
  icon?: ReactNode;
  before?: ReactNode;
  variant?: "default" | "account" | "field";
  children: ReactNode;
};

export function SettingsRow({
  label,
  labelId,
  description,
  descriptionId,
  icon,
  before,
  variant = "default",
  children,
}: Props) {
  return (
    <div
      data-slot="settings-row"
      data-detail={description != null}
      data-variant={variant}
      className="flex min-h-34 items-center gap-8 px-13 py-5 text-13 data-[detail=true]:min-h-55 data-[variant=account]:gap-13 data-[variant=field]:items-start data-[variant=field]:py-8"
    >
      {before}
      {icon != null && <RowIcon>{icon}</RowIcon>}
      <div className="min-w-1 flex-1">
        <div
          id={labelId}
          className={cn(
            "truncate",
            variant === "account" ? "text-15 font-semibold" : "font-medium",
          )}
        >
          {label}
        </div>
        {description != null && (
          <Caption as="div" id={descriptionId} className="wrap-anywhere">
            {description}
          </Caption>
        )}
      </div>
      {children}
    </div>
  );
}
