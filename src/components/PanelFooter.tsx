import { Clock, RefreshCw, Settings, TriangleAlert } from "lucide-react";
import { formatUpdate, useT } from "@/i18n";
import { Button } from "./Button";
import { ProgressMark } from "./ProgressMark";

type Props = {
  lastUpdate: number | null;
  now: number;
  syncing: boolean;
  failureLocale?: string;
  onRefresh: () => void;
  onSettings: () => void;
  shortcuts: { refresh: string; settings: string };
};

export function PanelFooter({
  lastUpdate,
  now,
  syncing,
  failureLocale,
  onRefresh,
  onSettings,
  shortcuts,
}: Props) {
  const t = useT();
  const UpdateIcon = failureLocale ? TriangleAlert : Clock;
  return (
    <footer className="flex shrink-0 flex-wrap items-center gap-5 border-t border-panel-separator py-5 pr-8 pl-13 text-11 text-row-secondary-text">
      <span className="mr-auto inline-flex items-center gap-5">
        {syncing ? (
          <>
            <ProgressMark label={t("panel.syncing")} />
            <span aria-hidden>{t("panel.syncing")}</span>
          </>
        ) : (
          lastUpdate !== null && (
            <>
              <UpdateIcon aria-hidden className="size-13 shrink-0" />
              {formatUpdate(lastUpdate, now, t, failureLocale)}
            </>
          )
        )}
      </span>
      <Button variant="ghost" size="sm" onClick={onRefresh}>
        <RefreshCw aria-hidden />
        {t("panel.refresh")}
        <kbd className="font-sans text-row-secondary-text">{shortcuts.refresh}</kbd>
      </Button>
      <Button variant="ghost" size="sm" onClick={onSettings}>
        <Settings aria-hidden />
        {t("panel.settings")}
        <kbd className="font-sans text-row-secondary-text">{shortcuts.settings}</kbd>
      </Button>
    </footer>
  );
}
