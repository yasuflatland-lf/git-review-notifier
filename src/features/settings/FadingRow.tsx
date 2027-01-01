import { History } from "lucide-react";
import type { JSX } from "react";
import { NumberToggleRow } from "@/components/NumberToggleRow";
import { useT } from "@/i18n";
import type { FadeDaysRangeDto } from "@/ipc/generated/FadeDaysRangeDto";
import type { FadingDto } from "@/ipc/generated/FadingDto";
import { useIpc } from "@/ipc/IpcProvider";
import { usePendingEdit } from "@/lib/usePendingEdit";

function equal(a: FadingDto, b: FadingDto) {
  return a.on === b.on && a.days === b.days;
}

export function FadingRow({
  saved,
  range,
}: {
  saved: FadingDto;
  range: FadeDaysRangeDto;
}): JSX.Element {
  const t = useT();
  const client = useIpc();
  const { shown, commit } = usePendingEdit(saved, equal, (next) => client.setFading(next));
  return (
    <NumberToggleRow
      name={t("settings.general.fade_old")}
      secondLine={t("settings.general.fade_old_note")}
      icon={<History />}
      unit={t("settings.general.fade_days", { count: shown.days })}
      value={shown.days}
      min={range.min}
      max={range.max}
      on={shown.on}
      onCommit={(days) => commit({ ...shown, days })}
      onToggle={(on) => commit({ ...shown, on })}
    />
  );
}
