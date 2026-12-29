import { Bot } from "lucide-react";
import { SettingsPage } from "@/components/SettingsPage";
import { ToggleRow } from "@/components/ToggleRow";
import { useT } from "@/i18n";
import { useIpc } from "@/ipc/IpcProvider";
import { Card } from "./Card";
import type { PageProps } from "./pages";

export function BotsPage({ state }: PageProps) {
  const client = useIpc();
  const t = useT();
  return (
    <SettingsPage title={t("settings.page.bots")} description={t("settings.bots.description")}>
      {state.knownBots.length ? (
        <Card>
          {state.knownBots.map(({ login, trusted }) => (
            <ToggleRow
              key={login}
              icon={<Bot />}
              name={login}
              switchLabel={t("settings.bots.switch")}
              value={trusted}
              onChange={(value) => client.setBotTrusted(login, value)}
            />
          ))}
        </Card>
      ) : (
        <p className="p-55 text-center text-15 text-row-secondary-text">
          {t("settings.bots.empty")}
        </p>
      )}
    </SettingsPage>
  );
}
