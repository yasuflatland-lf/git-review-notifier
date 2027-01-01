import { useEffect, useState } from "react";
import { Button } from "@/components/Button";
import { TitleBarStrip } from "@/components/TitleBarStrip";
import { I18nProvider, useT } from "@/i18n";
import type { SettingsStateDto } from "@/ipc/generated/SettingsStateDto";
import { useIpc } from "@/ipc/IpcProvider";
import { observe } from "@/ipc/observe";
import { cn } from "@/lib/class-names";
import { underTitleBar } from "@/lib/title-bar";
import { useDarkAppearance } from "@/lib/useDarkAppearance";
import { PatternsProvider } from "./grouping/PatternsProvider";
import { pages, type SettingsPageId } from "./pages";

export function Settings({ initialPage = "grouping" }: { initialPage?: SettingsPageId }) {
  const client = useIpc();
  const [state, setState] = useState<SettingsStateDto>();
  useDarkAppearance(state?.darkAppearance);
  const [page, setPage] = useState(() => pages.find(({ id }) => id === initialPage) ?? pages[0]);

  useEffect(
    () =>
      observe(
        () => client.settingsState(),
        (listener) => client.onSettingsState(listener),
        setState,
      ),
    [client],
  );

  if (!state) return <TitleBarStrip />;
  return (
    <I18nProvider tag={state.locale}>
      <PatternsProvider
        key={`${state.account.host}/${state.account.login}`}
        initial={state.patterns}
      >
        <div className="flex h-screen bg-panel-solid-bg">
          <div className="flex w-settings-sidebar shrink-0 flex-col border-r border-panel-separator bg-row-soft-bg">
            <TitleBarStrip />
            <Sidebar selected={page.id} onSelect={setPage} />
          </div>
          <page.component state={state} />
        </div>
      </PatternsProvider>
    </I18nProvider>
  );
}

function Sidebar({
  selected,
  onSelect,
}: {
  selected: SettingsPageId;
  onSelect: (page: (typeof pages)[number]) => void;
}) {
  const t = useT();
  return (
    <nav
      aria-label={t("settings.title")}
      className={cn("flex flex-1 flex-col gap-2 px-8 pb-13", !underTitleBar() && "pt-13")}
    >
      {pages.map((page) => {
        const current = page.id === selected;
        return (
          <Button
            key={page.id}
            variant="nav"
            aria-current={current ? "page" : undefined}
            onClick={() => onSelect(page)}
          >
            <page.icon aria-hidden />
            {t(page.title)}
          </Button>
        );
      })}
    </nav>
  );
}
