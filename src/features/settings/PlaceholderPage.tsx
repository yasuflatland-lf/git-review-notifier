import { SettingsPage } from "@/components/SettingsPage";
import { useT } from "@/i18n";

export function MutedPlaceholder() {
  const t = useT();
  return <SettingsPage title={t("settings.page.muted")}>{null}</SettingsPage>;
}
