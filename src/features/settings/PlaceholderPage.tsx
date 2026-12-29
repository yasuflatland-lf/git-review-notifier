import { SettingsPage } from "@/components/SettingsPage";
import { useT } from "@/i18n";

export function GroupingPlaceholder() {
  const t = useT();
  return <SettingsPage title={t("settings.page.grouping")}>{null}</SettingsPage>;
}

export function MutedPlaceholder() {
  const t = useT();
  return <SettingsPage title={t("settings.page.muted")}>{null}</SettingsPage>;
}
