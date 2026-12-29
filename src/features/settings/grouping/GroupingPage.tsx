import { useLayoutEffect, useRef } from "react";
import { PatternField } from "@/components/PatternField";
import { PatternPreview } from "@/components/PatternPreview";
import { SettingsPage } from "@/components/SettingsPage";
import { useT } from "@/i18n";
import { useIpc } from "@/ipc/IpcProvider";
import { Card } from "../Card";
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
      {selected && (
        <>
          <div className="space-y-5 text-11 text-row-secondary-text">
            <h3 className="font-medium">{t("settings.grouping.selected")}</h3>
            <PatternField
              ref={input}
              source={selected.source}
              slots={
                preview?.value.slots.filter(
                  ({ range: { start, end } }) =>
                    selected.source.slice(start, end) === preview.source.slice(start, end),
                ) ?? []
              }
              errorKey={error}
              onChange={patterns.edit}
            />
            <p>{t("settings.grouping.hint")}</p>
          </div>
          <div className="space-y-5">
            <h3 className="text-11 font-medium text-row-secondary-text">
              {t("settings.grouping.preview")}
            </h3>
            {result && (
              <Card>
                <PatternPreview
                  preview={result}
                  dimmed={error !== null}
                  onOpen={(url) => client.openTarget(url).catch(console.error)}
                />
              </Card>
            )}
          </div>
        </>
      )}
    </SettingsPage>
  );
}
