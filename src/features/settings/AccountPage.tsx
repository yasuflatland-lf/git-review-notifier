import { useEffect, useState } from "react";
import { Avatar } from "@/components/Avatar";
import { Button } from "@/components/Button";
import { Card } from "@/components/Card";
import { SettingsPage } from "@/components/SettingsPage";
import { SettingsRow } from "@/components/SettingsRow";
import { useT } from "@/i18n";
import { useIpc } from "@/ipc/IpcProvider";
import { observe } from "./observe";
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
  const { login, host } = state.account;
  const privateIncluded = state.scope === "privateIncluded";
  return (
    <SettingsPage title={t("settings.page.account")}>
      <Card>
        <SettingsRow
          variant="account"
          before={<Avatar url={avatarUrl} login={login} />}
          label={login}
          description={host}
        >
          <Button onClick={() => client.logOut()}>{t("settings.account.log_out")}</Button>
        </SettingsRow>
        <SettingsRow
          label={t("settings.account.permission")}
          description={t(privateIncluded ? "settings.account.private" : "settings.account.public")}
        >
          <Button
            onClick={() => client.startLogin(privateIncluded ? "publicOnly" : "privateIncluded")}
          >
            {t("settings.account.log_in_again")}
          </Button>
        </SettingsRow>
      </Card>
    </SettingsPage>
  );
}
