import { Globe, LayoutList } from "lucide-react";
import { type KeyboardEvent, useId, useState } from "react";
import { Button } from "@/components/Button";
import { Card } from "@/components/Card";
import { RowFailure } from "@/components/RowFailure";
import { SelectRow } from "@/components/SelectRow";
import { SettingsPage } from "@/components/SettingsPage";
import { SettingsRow } from "@/components/SettingsRow";
import { ToggleRow } from "@/components/ToggleRow";
import { languages, useT } from "@/i18n";
import { hasKind, useCommandFailure } from "@/ipc/commandFailure";
import type { CommandErrorDto } from "@/ipc/generated/CommandErrorDto";
import type { ModifierDto } from "@/ipc/generated/ModifierDto";
import type { ShortcutDto } from "@/ipc/generated/ShortcutDto";
import type { ShortcutErrorDto } from "@/ipc/generated/ShortcutErrorDto";
import { useIpc } from "@/ipc/IpcProvider";
import { send } from "@/ipc/send";
import { currentPlatform, type Platform } from "@/lib/platform";
import type { PageProps } from "./pages";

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

const punctuation: Record<string, string> = {
  Backquote: "`",
  Backslash: "\\",
  BracketLeft: "[",
  BracketRight: "]",
  Comma: ",",
  Equal: "=",
  Minus: "-",
  Period: ".",
  Quote: "'",
  Semicolon: ";",
  Slash: "/",
};

function formatShortcut({ modifiers, key }: ShortcutDto, platform: Platform): string {
  const mac = platform === "macos";
  const labels = mac
    ? { control: "⌃", alt: "⌥", shift: "⇧", meta: "⌘" }
    : { control: "Ctrl", alt: "Alt", shift: "Shift", meta: "Win" };
  return [...modifiers.map((modifier) => labels[modifier]), punctuation[key] ?? key].join(
    mac ? "" : "+",
  );
}

function ShortcutRow({ shortcut }: { shortcut: ShortcutDto | null }) {
  const t = useT();
  const client = useIpc();
  const [recording, setRecording] = useState(false);
  const { failure, run, clear } = useCommandFailure((reason) =>
    hasKind<ShortcutErrorDto>(reason, "clash", "unsupported") ? reason.kind : undefined,
  );
  const labelId = useId();
  const buttonId = useId();

  function record(event: KeyboardEvent<HTMLButtonElement>) {
    if (!recording) return;
    const modifiers: ModifierDto[] = [];
    if (event.ctrlKey) modifiers.push("control");
    if (event.altKey) modifiers.push("alt");
    if (event.shiftKey) modifiers.push("shift");
    if (event.metaKey) modifiers.push("meta");
    if (event.key === "Tab" && !event.ctrlKey && !event.altKey && !event.metaKey) return;
    event.preventDefault();
    if (event.key === "Escape") {
      setRecording(false);
      return;
    }
    if (!modifiers.length) return;
    const modifierOnly = /^(Control|Alt|Shift|Meta)(Left|Right)?$/.test(event.code);
    if (!event.code || event.repeat || modifierOnly) return;

    setRecording(false);
    run(client.setShortcut({ modifiers, key: event.code.replace(/^(Key|Digit)/, "") }));
  }

  const current = shortcut
    ? formatShortcut(shortcut, currentPlatform())
    : t("settings.general.not_set");

  return (
    <div>
      <SettingsRow labelId={labelId} label={t("settings.general.shortcut")}>
        <Button
          id={buttonId}
          aria-labelledby={`${labelId} ${buttonId}`}
          onClick={(event) => {
            event.currentTarget.focus();
            clear();
            setRecording(true);
          }}
          onKeyDown={record}
          onBlur={() => setRecording(false)}
        >
          {recording ? t("settings.general.record") : current}
        </Button>
      </SettingsRow>
      {failure && <RowFailure>{t(`settings.general.${failure}`)}</RowFailure>}
    </div>
  );
}
