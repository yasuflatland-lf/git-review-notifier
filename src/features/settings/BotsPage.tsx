import { Bot } from "lucide-react";
import { Card } from "@/components/Card";
import { EmptyState } from "@/components/EmptyState";
import { SettingsPage } from "@/components/SettingsPage";
import { ToggleRow } from "@/components/ToggleRow";
import { useT } from "@/i18n";
import { useIpc } from "@/ipc/IpcProvider";
import { send } from "@/ipc/send";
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
              onChange={(value) => send(client.setBotTrusted(login, value))}
            />
          ))}
        </Card>
      ) : (
        <EmptyState text={t("settings.bots.empty")} />
      )}
    </SettingsPage>
  );
}
