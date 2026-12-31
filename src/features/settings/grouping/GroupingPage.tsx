import { useRef } from "react";
import { flushSync } from "react-dom";
import { Button } from "@/components/Button";
import { Caption } from "@/components/Caption";
import { Card } from "@/components/Card";
import { PatternField } from "@/components/PatternField";
import { PatternPreview } from "@/components/PatternPreview";
import { RowFailure } from "@/components/RowFailure";
import { SettingsPage } from "@/components/SettingsPage";
import { SuccessText } from "@/components/SuccessText";
import { useT } from "@/i18n";
import { useIpc } from "@/ipc/IpcProvider";
import { send } from "@/ipc/send";
import type { PageProps } from "../pages";
import { PatternList } from "./PatternList";
import { usePatterns } from "./usePatterns";

const reasons = {
  missingId: "pattern.missing_id",
  duplicateSlot: "pattern.duplicate_slot",
  totalWithoutN: "pattern.total_without_n",
  nothingBeforeId: "pattern.nothing_before_id",
  unknownSlot: "pattern.unknown_slot",
} as const;

export function GroupingPage({ state }: PageProps) {
  const t = useT();
  const client = useIpc();
  const patterns = usePatterns(state);
  const { draft, isNew, outcome, preview, result } = patterns;
  const blankNew = isNew && patterns.blank;
  const rejection = preview?.value.outcome;
  const error = !blankNew && rejection?.kind === "rejected" ? reasons[rejection.error.kind] : null;
  const label = t(isNew ? "settings.grouping.new" : "settings.grouping.selected");
  const input = useRef<HTMLInputElement>(null);
  const addButton = useRef<HTMLButtonElement>(null);

  // The pressed button can become disabled or disappear, which would lose the keyboard focus.
  function thenFocusField(action: () => void) {
    flushSync(action);
    (input.current ?? addButton.current)?.focus();
  }

  return (
    <SettingsPage
      title={t("settings.page.grouping")}
      description={t("settings.grouping.description")}
    >
      <PatternList
        patterns={patterns}
        addButton={addButton}
        onAdd={() => thenFocusField(patterns.add)}
      />
      {patterns.saveFailure && <RowFailure>{t("settings.grouping.save_failed")}</RowFailure>}
      {patterns.open && (
        <div className="space-y-5">
          <Caption as="h3" weight="medium">
            {label}
          </Caption>
          <PatternField
            ref={input}
            label={label}
            source={draft}
            slots={
              preview?.value.slots.filter(
                ({ start, end }) => draft.slice(start, end) === preview.source.slice(start, end),
              ) ?? []
            }
            errorKey={error}
            onChange={patterns.edit}
            onConfirm={patterns.confirm}
          />
          <Caption>{t("settings.grouping.hint")}</Caption>
          <div className="flex items-center justify-end gap-8">
            <SuccessText>{outcome && t(`settings.grouping.${outcome}`)}</SuccessText>
            <Button disabled={!patterns.canCancel} onClick={() => thenFocusField(patterns.cancel)}>
              {t("settings.grouping.cancel")}
            </Button>
            <Button
              variant="primary"
              disabled={!patterns.canConfirm}
              onClick={() => thenFocusField(patterns.confirm)}
            >
              {t(isNew ? "settings.grouping.confirm_new" : "settings.grouping.save")}
            </Button>
          </div>
        </div>
      )}
      {result && patterns.open && !blankNew && (
        <div className="space-y-5">
          <Caption as="h3" weight="medium">
            {t("settings.grouping.preview")}
          </Caption>
          <Card>
            <PatternPreview
              preview={result}
              dimmed={error !== null}
              onOpen={(url) => send(client.openTarget(url))}
            />
          </Card>
        </div>
      )}
    </SettingsPage>
  );
}
