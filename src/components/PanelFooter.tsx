import { Clock, LoaderCircle, RefreshCw, Settings, TriangleAlert } from "lucide-react";
import { formatUpdate, useT } from "@/i18n";
import { Button } from "./Button";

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
          <LoaderCircle
            role="progressbar"
            aria-label={t("panel.syncing")}
            className="size-13 shrink-0 animate-spin"
          />
        ) : (
          lastUpdate !== null && <UpdateIcon aria-hidden className="size-13 shrink-0" />
        )}
        {lastUpdate !== null && formatUpdate(lastUpdate, now, t, failureLocale)}
      </span>
      <Button variant="ghost" size="sm" onClick={onRefresh}>
        <RefreshCw aria-hidden />
        {t("panel.refresh")}
        <kbd className="font-sans text-row-faint-text">{shortcuts.refresh}</kbd>
      </Button>
      <Button variant="ghost" size="sm" onClick={onSettings}>
        <Settings aria-hidden />
        {t("panel.settings")}
        <kbd className="font-sans text-row-faint-text">{shortcuts.settings}</kbd>
      </Button>
    </footer>
  );
}
