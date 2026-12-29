import { BellOff } from "lucide-react";
import { useT } from "@/i18n";
export function MutedMark() {
  const t = useT();
  return <BellOff role="img" aria-label={t("row.muted")} className="size-badge-icon shrink-0" />;
}
