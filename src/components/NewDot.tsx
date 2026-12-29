import { useT } from "@/i18n";
export function NewDot() {
  const t = useT();
  return (
    <span
      role="img"
      aria-label={t("row.new_activity")}
      className="size-8 rounded-full bg-new-dot-bg"
    />
  );
}
