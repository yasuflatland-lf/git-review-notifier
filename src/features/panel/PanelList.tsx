import { type ReactNode, useRef, useState } from "react";
import { Banner } from "@/components/Banner";
import { Caption } from "@/components/Caption";
import { EmptyState } from "@/components/EmptyState";
import { NewDot } from "@/components/NewDot";
import { PanelFooter } from "@/components/PanelFooter";
import { RowSkeleton } from "@/components/RowSkeleton";
import { SearchField, type SearchFieldHandle } from "@/components/SearchField";
import { type PanelTab, SectionList } from "@/components/SectionList";
import { SegmentedControl } from "@/components/SegmentedControl";
import { formatUpdate, useT } from "@/i18n";
import type { PanelStateDto } from "@/ipc/generated/PanelStateDto";
import { useIpc } from "@/ipc/IpcProvider";
import { send } from "@/ipc/send";
import { currentPlatform } from "@/lib/platform";
import { type BannerAction, panelBanner } from "./panelBanner";
import { panelPlaceholder } from "./panelPlaceholder";
import { panelShortcutLabel } from "./panelShortcuts";
import { useCollapseToggle } from "./useCollapseToggle";
import { usePanelKeys } from "./usePanelKeys";
import { usePanelSearch } from "./usePanelSearch";
import { usePanelVisit } from "./usePanelVisit";
import { useSelection } from "./useSelection";
import { visibleLists } from "./visibleLists";

export function PanelList({ state, now }: { state: PanelStateDto; now: number }): ReactNode {
  const ipc = useIpc();
  const t = useT();
  const { tree, sync, locale, update } = state;
  const { failure, lastSuccess } = sync;
  const failureLocale = failure ? locale : undefined;
  const search = useRef<SearchFieldHandle>(null);
  const input = useRef<HTMLInputElement>(null);
  const {
    open: searchOpen,
    setOpen: setSearchOpen,
    query,
    change: changeQuery,
    close: closeSearch,
  } = usePanelSearch(state.query);
  const [tab, setTab] = useState<PanelTab>("toDo");
  const visible = visibleLists(tree, tab, searchOpen);
  const toggle = useCollapseToggle(visible);
  const { open, close, restart } = usePanelVisit(closeSearch);

  function refresh() {
    send(ipc.refresh());
  }
  function settings() {
    send(ipc.openSettings());
  }
  function login() {
    send(ipc.settingsState().then(({ scope }) => ipc.startLogin(scope)));
  }
  function bannerClick(action: BannerAction) {
    switch (action.kind) {
      case "refresh":
        return refresh;
      case "logIn":
        return login;
      case "open":
        return () => open(action.url);
    }
  }

  const banner = panelBanner(sync, update, locale);
  const selection = useSelection(
    visible,
    input,
    toggle,
    searchOpen,
    banner?.button ? banner.id : undefined,
  );
  function changeTab(next: PanelTab) {
    selection.scrollToTop();
    setTab(next);
  }
  usePanelKeys(close, {
    input,
    searchOpen,
    closeSearch,
    selection,
    refresh,
    settings,
    onFocus: () => {
      restart();
      setTab("toDo");
    },
    switchTab: () => changeTab(tab === "toDo" ? "watching" : "toDo"),
    openSearch(text) {
      if (text) return search.current?.openWith(query + text);
      setSearchOpen(true);
      input.current?.focus({ preventScroll: true });
    },
  });

  const platform = currentPlatform();
  const bannerRow = banner && (
    <div className="mx-5 mb-5">
      <Banner
        kind={banner.kind}
        text={t(banner.text.key, banner.text.params)}
        button={
          banner.button && {
            label: t(banner.button.label),
            onClick: bannerClick(banner.button.action),
            selected: selection.selectedId === banner.id,
            onSelect: () => selection.point(banner.id),
          }
        }
      />
    </div>
  );
  const model = panelPlaceholder({
    phase: sync.phase,
    lists: visible,
    matchCount: tree.matchCount,
    searchOpen,
    query,
    lastSuccess,
    tab,
  });
  let placeholder: ReactNode;
  switch (model?.kind) {
    case "skeleton":
      placeholder = (
        <>
          <RowSkeleton />
          <RowSkeleton />
          <RowSkeleton />
        </>
      );
      break;
    case "noMatch":
      placeholder = (
        <EmptyState
          icon="search"
          text={t("panel.search.no_match", { query })}
          button={{ label: t("panel.search.close"), onClick: closeSearch }}
        />
      );
      break;
    case "empty":
      if (lastSuccess === null) break;
      placeholder = (
        <EmptyState
          icon="check"
          text={t(model.tab === "watching" ? "panel.empty.watching" : "panel.empty.to_do")}
          detail={formatUpdate(lastSuccess, now, t, failureLocale)}
        />
      );
  }

  return (
    <div
      ref={selection.list}
      className="flex min-h-0 flex-col"
      onClickCapture={() => input.current?.focus({ preventScroll: true })}
    >
      <header className="flex h-55 shrink-0 items-center justify-between gap-8 px-13 pt-13 pb-8">
        {!searchOpen && (
          <SegmentedControl
            value={tab}
            onChange={changeTab}
            options={[
              {
                value: "toDo",
                label: t("panel.tab.to_do"),
                trailing: state.badge > 0 ? state.badge : null,
              },
              {
                value: "watching",
                label: t("panel.tab.watching"),
                trailing: tree.watchingHasNewActivity ? <NewDot /> : null,
              },
            ]}
          />
        )}
        <SearchField
          ref={search}
          persistentInput={input}
          open={searchOpen}
          query={query}
          matchCount={tree.matchCount}
          placeholderKey="panel.search.placeholder"
          onOpenChange={setSearchOpen}
          onQueryChange={changeQuery}
        />
      </header>
      <SectionList
        tree={visible}
        now={now}
        selectedId={selection.selectedId}
        onSelect={selection.point}
        isOpen={selection.isOpen}
        onToggleDetails={selection.toggleDetails}
        before={
          <>
            {bannerRow}
            {placeholder}
          </>
        }
        after={
          state.truncated && <Caption className="p-13 text-center">{t("panel.limit")}</Caption>
        }
        onOpen={open}
        onToggle={selection.toggle}
      />
      <PanelFooter
        lastUpdate={lastSuccess}
        now={now}
        failureLocale={failureLocale}
        syncing={sync.phase === "syncing"}
        onRefresh={refresh}
        onSettings={settings}
        shortcuts={{
          refresh: panelShortcutLabel("refresh", platform),
          settings: panelShortcutLabel("settings", platform),
        }}
      />
    </div>
  );
}
