import { useLayoutEffect, useRef } from "react";
import { Caption } from "@/components/Caption";
import { Card } from "@/components/Card";
import { PatternField } from "@/components/PatternField";
import { PatternPreview } from "@/components/PatternPreview";
import { RowFailure } from "@/components/RowFailure";
import { SettingsPage } from "@/components/SettingsPage";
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
  const { selected, preview, result } = patterns;
  const outcome = preview?.value.outcome;
  const error = outcome?.kind === "rejected" ? reasons[outcome.error.kind] : null;
  const input = useRef<HTMLInputElement>(null);
  const adding = useRef(false);
  useLayoutEffect(() => {
    if (adding.current) input.current?.focus();
    adding.current = false;
  });

  return (
    <SettingsPage
      title={t("settings.page.grouping")}
      description={t("settings.grouping.description")}
    >
      <PatternList
        patterns={patterns}
        onAdd={() => {
          adding.current = true;
          patterns.add();
        }}
      />
      {patterns.saveFailure && <RowFailure>{t("settings.grouping.save_failed")}</RowFailure>}
      {selected && (
        <>
          <div className="space-y-5">
            <Caption as="h3" weight="medium">
              {t("settings.grouping.selected")}
            </Caption>
            <PatternField
              ref={input}
              label={t("settings.grouping.selected")}
              source={selected.source}
              slots={
                preview?.value.slots.filter(
                  ({ start, end }) =>
                    selected.source.slice(start, end) === preview.source.slice(start, end),
                ) ?? []
              }
              errorKey={error}
              onChange={patterns.edit}
            />
            <Caption>{t("settings.grouping.hint")}</Caption>
          </div>
          <div className="space-y-5">
            <Caption as="h3" weight="medium">
              {t("settings.grouping.preview")}
            </Caption>
            {result && (
              <Card>
                <PatternPreview
                  preview={result}
                  dimmed={error !== null}
                  onOpen={(url) => send(client.openTarget(url))}
                />
              </Card>
            )}
          </div>
        </>
      )}
    </SettingsPage>
  );
}
