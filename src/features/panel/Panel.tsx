import { type ReactNode, useEffect, useRef, useState } from "react";
import { Banner } from "@/components/Banner";
import { EmptyState } from "@/components/EmptyState";
import { PanelFooter } from "@/components/PanelFooter";
import { RowSkeleton } from "@/components/RowSkeleton";
import { SearchField, type SearchFieldHandle } from "@/components/SearchField";
import { SectionList } from "@/components/SectionList";
import { SegmentedControl } from "@/components/SegmentedControl";
import { formatClockTime, formatUpdate, I18nProvider, useT } from "@/i18n";
import type { CollapseKeyDto } from "@/ipc/generated/CollapseKeyDto";
import type { PanelStateDto } from "@/ipc/generated/PanelStateDto";
import { useIpc } from "@/ipc/IpcProvider";
import { usePanelHeight } from "./usePanelHeight";
import { usePanelKeys } from "./usePanelKeys";
import { useSelection } from "./useSelection";

type Props = { renderLogin?: (state: PanelStateDto) => ReactNode };

// Only a panel state can supply a failure banner. Keep the last state on command errors.
function send(command: Promise<void>) {
  void command.catch(() => {});
}

export function Panel({ renderLogin }: Props) {
  const ipc = useIpc();
  const [state, setState] = useState<PanelStateDto>();
  const panel = usePanelHeight();
  const [now, setNow] = useState(Date.now);
  useEffect(() => {
    const updateTime = () => setNow(Date.now());
    const timer = setInterval(updateTime, 60_000);
    window.addEventListener("focus", updateTime);

    let acceptInitial = true;
    function receiveState(next: PanelStateDto) {
      acceptInitial = false;
      updateTime();
      setState(next);
    }
    const unsubscribe = ipc.onPanelState(receiveState);
    send(
      ipc.panelState().then((initial) => {
        if (acceptInitial) receiveState(initial);
      }),
    );
    return () => {
      acceptInitial = false;
      unsubscribe();
      clearInterval(timer);
      window.removeEventListener("focus", updateTime);
    };
  }, [ipc]);

  return (
    <div
      ref={panel}
      data-testid="panel"
      className="panel-surface flex w-panel max-h-panel flex-col overflow-hidden rounded-13 inset-ring-1 inset-ring-panel-border"
    >
      {state && (
        <I18nProvider tag={state.locale}>
          {state.access.kind === "login" ? (
            <LoginSlot state={state} renderLogin={renderLogin} />
          ) : (
            <PanelList state={state} now={now} />
          )}
        </I18nProvider>
      )}
    </div>
  );
}

function LoginSlot({ state, renderLogin }: Props & { state: PanelStateDto }) {
  const ipc = useIpc();
  usePanelKeys(() => {
    send(ipc.setSearchQuery(""));
    send(ipc.panelClosed());
  });
  return renderLogin ? renderLogin(state) : <div />;
}

const failureMessages = {
  offline: "banner.offline",
  gitHubFailing: "banner.github_failing",
  loginExpired: "banner.login_expired",
  loginRevoked: "banner.login_revoked",
  rateLimited: "banner.rate_limited",
} as const;

function PanelList({ state, now }: { state: PanelStateDto; now: number }) {
  const ipc = useIpc();
  const t = useT();
  const { tree, sync, view, locale } = state;
  const { failure, lastSuccess } = sync;
  const failureLocale = failure ? locale : undefined;
  const search = useRef<SearchFieldHandle>(null);
  const input = useRef<HTMLInputElement>(null);
  const [searchOpen, setSearchOpen] = useState(Boolean(state.query));
  // IPC echoes may lag behind the next keystroke.
  const [query, setQuery] = useState(state.query);

  function changeQuery(text: string) {
    setQuery(text);
    send(ipc.setSearchQuery(text));
  }
  function closeSearch() {
    setSearchOpen(false);
    changeQuery("");
  }
  function close() {
    closeSearch();
    send(ipc.panelClosed());
  }
  function refresh() {
    send(ipc.refresh());
  }
  function settings() {
    send(ipc.openSettings());
  }
  function setView(next: PanelStateDto["view"]) {
    send(ipc.setView(next));
  }
  function login() {
    send(ipc.settingsState().then(({ scope }) => ipc.startLogin(scope)));
  }
  function toggle(key: CollapseKeyDto) {
    if (query || state.query) return;
    const section = tree.sections.find((s) => s.key === key.section);
    const collapsed =
      key.kind === "section"
        ? section?.collapsed
        : section?.entries.some(
            (entry) =>
              entry.kind === "group" && entry.group.key === key.group && entry.group.collapsed,
          );
    send(ipc.setCollapsed(key, !collapsed));
  }

  let action: { id: string; label: string; onClick: () => void } | undefined;
  if (failure?.kind === "gitHubFailing") {
    action = { id: failure.kind, label: t("banner.refresh"), onClick: refresh };
  } else if (failure?.kind === "loginExpired" || failure?.kind === "loginRevoked") {
    action = { id: failure.kind, label: t("banner.log_in_again"), onClick: login };
  }
  const selection = useSelection(tree, action?.id);
  usePanelKeys(close, {
    input,
    searchOpen,
    closeSearch,
    selection,
    refresh,
    settings,
    switchView: () => setView(view === "forYou" ? "byRepository" : "forYou"),
    openSearch(text) {
      if (text) return search.current?.openWith(query + text);
      setSearchOpen(true);
      input.current?.focus({ preventScroll: true });
    },
  });

  const modifier = navigator.platform.startsWith("Mac") ? "⌘" : "Ctrl+";
  const banner = failure && (
    <div className="mx-5 mb-5">
      <Banner
        kind="failure"
        text={t(
          failureMessages[failure.kind],
          failure.kind === "rateLimited"
            ? { time: formatClockTime(failure.reset, locale) }
            : undefined,
        )}
        button={
          action && {
            label: action.label,
            onClick: action.onClick,
            selected: selection.selectedId === action.id,
            onSelect: () => selection.select(action.id),
          }
        }
      />
    </div>
  );
  let placeholder: ReactNode;
  if (sync.phase === "firstSync") {
    placeholder = (
      <>
        <RowSkeleton />
        <RowSkeleton />
        <RowSkeleton />
      </>
    );
  } else if (!tree.sections.length) {
    placeholder =
      tree.matchCount === 0 && searchOpen ? (
        <EmptyState
          icon="search"
          text={t("panel.search.no_match", { query })}
          button={{ label: t("panel.search.close"), onClick: closeSearch }}
        />
      ) : (
        <EmptyState
          icon="check"
          text={t("panel.empty")}
          detail={
            lastSuccess === null ? undefined : formatUpdate(lastSuccess, now, t, failureLocale)
          }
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
            value={view}
            onChange={setView}
            options={[
              { value: "forYou", label: t("panel.view.for_you") },
              { value: "byRepository", label: t("panel.view.by_repository") },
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
        tree={tree}
        now={now}
        selectedId={selection.selectedId}
        onSelect={selection.select}
        before={
          <>
            {banner}
            {placeholder}
          </>
        }
        after={
          state.truncated && (
            <p className="p-13 text-center text-11 text-row-secondary-text">{t("panel.limit")}</p>
          )
        }
        onOpen={(url) => {
          send(ipc.openTarget(url).then(close));
        }}
        onToggle={toggle}
      />
      <PanelFooter
        lastUpdate={lastSuccess}
        now={now}
        failureLocale={failureLocale}
        syncing={sync.phase === "syncing"}
        onRefresh={refresh}
        onSettings={settings}
        shortcuts={{ refresh: `${modifier}R`, settings: `${modifier},` }}
      />
    </div>
  );
}
