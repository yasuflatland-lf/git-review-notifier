import { LoaderCircle, RefreshCw, Settings } from "lucide-react";
import { formatRelativeTime, useT } from "@/i18n";
import { Button } from "./Button";

type Props = {
  lastUpdate: number | null;
  now: number;
  syncing: boolean;
  onRefresh: () => void;
  onSettings: () => void;
  shortcuts: { refresh: string; settings: string };
};

export function PanelFooter({ lastUpdate, now, syncing, onRefresh, onSettings, shortcuts }: Props) {
  const t = useT();
  return (
    <footer className="flex shrink-0 items-center gap-5 border-t border-panel-separator py-5 pr-8 pl-13 text-11 text-row-secondary-text">
      <span className="mr-auto inline-flex items-center gap-5">
        {syncing && (
          <LoaderCircle
            role="progressbar"
            aria-label={t("panel.syncing")}
            className="size-13 shrink-0 animate-spin"
          />
        )}
        {lastUpdate !== null &&
          (now - lastUpdate < 60000
            ? t("panel.updated_now")
            : t("panel.updated", { time: formatRelativeTime(lastUpdate, now, t) }))}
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
