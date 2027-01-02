import { BellOff } from "lucide-react";
import { useT } from "@/i18n";
export function MutedMark({ id }: { id?: string }) {
  const t = useT();
  return (
    <BellOff
      id={id}
      role="img"
      aria-label={t("row.muted")}
      className="size-badge-icon stroke-badge-icon shrink-0"
    />
  );
}
