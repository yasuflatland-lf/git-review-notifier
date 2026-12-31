import { type KeyboardEvent, useId, useState } from "react";
import { Button } from "@/components/Button";
import { RowFailure } from "@/components/RowFailure";
import { SettingsRow } from "@/components/SettingsRow";
import { useT } from "@/i18n";
import { hasKind, useCommandFailure } from "@/ipc/commandFailure";
import type { ShortcutDto } from "@/ipc/generated/ShortcutDto";
import type { ShortcutErrorDto } from "@/ipc/generated/ShortcutErrorDto";
import { useIpc } from "@/ipc/IpcProvider";
import { currentPlatform } from "@/lib/platform";
import { readKeyPress } from "./keyPress";
import { shortcutLabel } from "./shortcutLabel";

export function ShortcutRow({ shortcut }: { shortcut: ShortcutDto | null }) {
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
    const outcome = readKeyPress(event);
    if (outcome.kind === "passThrough") return;
    event.preventDefault();
    if (outcome.kind === "ignore") return;
    setRecording(false);
    if (outcome.kind === "record") run(client.setShortcut(outcome.keys));
  }

  const current = shortcut
    ? shortcutLabel(shortcut, currentPlatform())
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
