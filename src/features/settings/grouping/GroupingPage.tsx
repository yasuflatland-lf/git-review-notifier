import { useRef } from "react";
import { flushSync } from "react-dom";
import { Button } from "@/components/Button";
import { Card } from "@/components/Card";
import { PatternField } from "@/components/PatternField";
import { PatternPreview } from "@/components/PatternPreview";
import { RowFailure } from "@/components/RowFailure";
import { SettingsPage } from "@/components/SettingsPage";
import { SettingsRow } from "@/components/SettingsRow";
import { SettingsSection } from "@/components/SettingsSection";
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
    <SettingsPage title={t("settings.page.grouping")}>
      <SettingsSection heading={t("settings.grouping.patterns")}>
        <PatternList
          patterns={patterns}
          addButton={addButton}
          onAdd={() => thenFocusField(patterns.add)}
        />
        {patterns.saveFailure && <RowFailure>{t("settings.grouping.save_failed")}</RowFailure>}
      </SettingsSection>
      {patterns.open && (
        <SettingsSection heading={label}>
          <Card>
            <SettingsRow
              label={t("settings.grouping.format")}
              description={t("settings.grouping.hint")}
              variant="field"
            >
              <div className="min-w-1 flex-1">
                <PatternField
                  ref={input}
                  label={label}
                  source={draft}
                  slots={
                    preview?.value.slots.filter(
                      ({ start, end }) =>
                        draft.slice(start, end) === preview.source.slice(start, end),
                    ) ?? []
                  }
                  errorKey={error}
                  onChange={patterns.edit}
                  onConfirm={patterns.confirm}
                />
              </div>
            </SettingsRow>
            <div className="flex items-center justify-end gap-8 px-13 py-5">
              <SuccessText>{outcome && t(`settings.grouping.${outcome}`)}</SuccessText>
              <Button
                disabled={!patterns.canCancel}
                onClick={() => thenFocusField(patterns.cancel)}
              >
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
          </Card>
        </SettingsSection>
      )}
      {result && patterns.open && !blankNew && (
        <SettingsSection heading={t("settings.grouping.preview")}>
          <Card>
            <PatternPreview
              preview={result}
              dimmed={error !== null}
              onOpen={(url) => send(client.openTarget(url))}
            />
          </Card>
        </SettingsSection>
      )}
    </SettingsPage>
  );
}
