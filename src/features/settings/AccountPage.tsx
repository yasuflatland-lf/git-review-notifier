import { useEffect, useState } from "react";
import { Avatar } from "@/components/Avatar";
import { Button } from "@/components/Button";
import { Card } from "@/components/Card";
import { RowFailure } from "@/components/RowFailure";
import { SettingsPage } from "@/components/SettingsPage";
import { SettingsRow } from "@/components/SettingsRow";
import { SettingsSection } from "@/components/SettingsSection";
import { useT } from "@/i18n";
import { useCommandFailure } from "@/ipc/commandFailure";
import { useIpc } from "@/ipc/IpcProvider";
import { observe } from "@/ipc/observe";
import { send } from "@/ipc/send";
import type { PageProps } from "./pages";

function useAvatarUrl() {
  const client = useIpc();
  const [url, setUrl] = useState<string | null>(null);
  useEffect(
    () =>
      observe(
        () => client.panelState(),
        (listener) => client.onPanelState(listener),
        (panel) => setUrl(panel.avatarUrl),
      ),
    [client],
  );

  return url;
}

export function AccountPage({ state }: PageProps) {
  const client = useIpc();
  const t = useT();
  const avatarUrl = useAvatarUrl();
  const { failure, run } = useCommandFailure(() => true);
  const { login, host } = state.account;
  const privateIncluded = state.scope === "privateIncluded";

  return (
    <SettingsPage title={t("settings.page.account")}>
      <SettingsSection heading={t("settings.account.heading")}>
        <Card>
          <div>
            <SettingsRow
              variant="account"
              before={<Avatar url={avatarUrl} login={login} size="lg" />}
              label={login}
              description={host}
            >
              <Button onClick={() => run(client.logOut())}>{t("settings.account.log_out")}</Button>
            </SettingsRow>
            {failure && <RowFailure>{t("settings.account.log_out_failed")}</RowFailure>}
          </div>
          <SettingsRow
            label={t("settings.account.permission")}
            description={t(
              privateIncluded ? "settings.account.private" : "settings.account.public",
            )}
          >
            <Button onClick={() => send(client.startLogin(state.otherScope))}>
              {t("settings.account.log_in_again")}
            </Button>
          </SettingsRow>
        </Card>
      </SettingsSection>
    </SettingsPage>
  );
}
