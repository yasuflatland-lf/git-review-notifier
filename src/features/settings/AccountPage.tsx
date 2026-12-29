import { useEffect, useState } from "react";
import { Avatar } from "@/components/Avatar";
import { Button } from "@/components/Button";
import { SettingsPage } from "@/components/SettingsPage";
import { useT } from "@/i18n";
import { useIpc } from "@/ipc/IpcProvider";
import { Card } from "./Card";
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
        <div className="flex min-h-55 items-center gap-13 px-13 py-5">
          <Avatar url={avatarUrl} login={login} />
          <div className="min-w-1 flex-1">
            <div className="truncate text-15 font-semibold">{login}</div>
            <div className="truncate text-11 text-row-secondary-text">{host}</div>
          </div>
          <Button onClick={() => client.logOut()}>{t("settings.account.log_out")}</Button>
        </div>
        <div className="flex min-h-55 items-center gap-13 px-13 py-5">
          <div className="flex-1">
            <div className="font-medium">{t("settings.account.permission")}</div>
            <div className="text-11 text-row-secondary-text">
              {t(privateIncluded ? "settings.account.private" : "settings.account.public")}
            </div>
          </div>
          <Button
            onClick={() => client.startLogin(privateIncluded ? "publicOnly" : "privateIncluded")}
          >
            {t("settings.account.log_in_again")}
          </Button>
        </div>
      </Card>
    </SettingsPage>
  );
}
