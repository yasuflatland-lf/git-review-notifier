import { Globe, LayoutList } from "lucide-react";
import { Card } from "@/components/Card";
import { RowFailure } from "@/components/RowFailure";
import { SelectRow } from "@/components/SelectRow";
import { SettingsPage } from "@/components/SettingsPage";
import { ToggleRow } from "@/components/ToggleRow";
import { languages, useT } from "@/i18n";
import { hasKind, useCommandFailure } from "@/ipc/commandFailure";
import type { CommandErrorDto } from "@/ipc/generated/CommandErrorDto";
import { useIpc } from "@/ipc/IpcProvider";
import { send } from "@/ipc/send";
import type { PageProps } from "./pages";
import { ShortcutRow } from "./ShortcutRow";

export function GeneralPage({ state }: PageProps) {
  const t = useT();
  const client = useIpc();
  const { failure, run } = useCommandFailure((reason) =>
    hasKind<CommandErrorDto>(reason, "systemFailed") ? reason : undefined,
  );
  return (
    <SettingsPage title={t("settings.page.general")}>
      <Card>
        <SelectRow
          name={t("settings.general.language")}
          secondLine={
            state.language.kind === "matchSystem"
              ? t("settings.general.system_language", {
                  language: languages.find(({ tag }) => tag === state.locale)?.name ?? state.locale,
                })
              : undefined
          }
          icon={<Globe />}
          options={[
            { value: "matchSystem", label: t("settings.general.match_system") },
            ...languages.map(({ tag, name }) => ({ value: tag, label: name })),
          ]}
          value={state.language.kind === "explicit" ? state.language.locale : "matchSystem"}
          onChange={(locale) =>
            send(
              client.setLanguage(
                locale === "matchSystem" ? { kind: "matchSystem" } : { kind: "explicit", locale },
              ),
            )
          }
        />
      </Card>
      <Card>
        <SelectRow
          name={t("settings.general.panel_sections")}
          secondLine={
            state.view === "forYou"
              ? t("settings.general.sections_for_you")
              : t("settings.general.sections_by_repository")
          }
          icon={<LayoutList />}
          options={[
            { value: "forYou", label: t("panel.view.for_you") },
            { value: "byRepository", label: t("panel.view.by_repository") },
          ]}
          value={state.view}
          onChange={(value) => {
            if (value === "forYou" || value === "byRepository") send(client.setView(value));
          }}
        />
      </Card>
      <Card>
        <div>
          <ToggleRow
            name={t("settings.general.launch_at_login")}
            value={state.launchAtLogin}
            onChange={(value) => run(client.setLaunchAtLogin(value))}
          />
          {failure && <RowFailure>{t("settings.general.launch_at_login_failed")}</RowFailure>}
        </div>
        <ShortcutRow shortcut={state.shortcut} />
      </Card>
    </SettingsPage>
  );
}
