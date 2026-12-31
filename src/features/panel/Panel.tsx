import { type ComponentProps, type ReactNode, useEffect, useRef, useState } from "react";
import { Banner } from "@/components/Banner";
import { Caption } from "@/components/Caption";
import { EmptyState } from "@/components/EmptyState";
import { NewDot } from "@/components/NewDot";
import { PanelFooter } from "@/components/PanelFooter";
import { RowSkeleton } from "@/components/RowSkeleton";
import { SearchField, type SearchFieldHandle } from "@/components/SearchField";
import { type PanelTab, SectionList } from "@/components/SectionList";
import { SegmentedControl } from "@/components/SegmentedControl";
import { Login } from "@/features/onboarding/Login";
import { formatClockTime, formatUpdate, I18nProvider, useT } from "@/i18n";
import type { CollapseKeyDto } from "@/ipc/generated/CollapseKeyDto";
import type { PanelStateDto } from "@/ipc/generated/PanelStateDto";
import { useIpc } from "@/ipc/IpcProvider";
import { currentPlatform } from "@/lib/platform";
import { send } from "./send";
import { usePanelHeight } from "./usePanelHeight";
import { usePanelKeys } from "./usePanelKeys";
import { useSelection } from "./useSelection";

function WaitingPanel() {
  const ipc = useIpc();
  usePanelKeys(() => send(ipc.panelClosed()));
  return null;
}

// Only the latest command for each key can hand control back to received state.
function usePending<T>() {
  const requests = useRef(new Map<string, { value: T }>());
  function request(key: string, value: T, command: Promise<void>) {
    const current = { value };
    requests.current.set(key, current);
    send(
      command.finally(() => {
        if (requests.current.get(key) === current) requests.current.delete(key);
      }),
    );
  }
  return {
    value: (key: string) => requests.current.get(key)?.value,
    request,
  };
}

export function Panel() {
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
      className={
        state
          ? "panel-surface flex w-panel max-h-panel flex-col overflow-hidden rounded-13 inset-ring-1 inset-ring-panel-border"
          : "h-screen overflow-hidden rounded-13 bg-panel-solid-bg"
      }
    >
      {state ? (
        <I18nProvider tag={state.locale}>
          {state.access.kind === "login" ? (
            <LoginSlot>
              <Login state={state.access.state} account={state.account} />
            </LoginSlot>
          ) : (
            <PanelList state={state} now={now} />
          )}
        </I18nProvider>
      ) : (
        <WaitingPanel />
      )}
    </div>
  );
}

function LoginSlot({ children }: { children: ReactNode }) {
  const ipc = useIpc();
  usePanelKeys(() => {
    send(ipc.setSearchQuery(""));
    send(ipc.panelClosed());
  });
  return children;
}

type PanelBanner = ComponentProps<typeof Banner> & { id: string };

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
  const { tree, sync, locale, update } = state;
  const { failure, lastSuccess } = sync;
  const failureLocale = failure ? locale : undefined;
  const search = useRef<SearchFieldHandle>(null);
  const input = useRef<HTMLInputElement>(null);
  const [searchOpen, setSearchOpen] = useState(Boolean(state.query));
  // IPC echoes may lag behind the next keystroke.
  const [query, setQuery] = useState(state.query);

  const [tab, setTab] = useState<PanelTab>("toDo");
  const visible = {
    toDo: searchOpen || tab === "toDo" ? tree.toDo : [],
    watching: searchOpen || tab === "watching" ? tree.watching : [],
  };
  const pendingCollapse = usePending<boolean>();
  const opening = useRef(false);
  const session = useRef(0);

  function open(url: string) {
    if (opening.current) return;
    opening.current = true;
    const started = session.current;
    send(
      ipc
        .openTarget(url)
        .then(() => {
          if (session.current === started) close();
        })
        .finally(() => {
          opening.current = false;
        }),
    );
  }
  function changeQuery(text: string) {
    setQuery(text);
    send(ipc.setSearchQuery(text));
  }
  function closeSearch() {
    setSearchOpen(false);
    changeQuery("");
  }
  function close() {
    session.current++;
    closeSearch();
    send(ipc.panelClosed());
  }
  function refresh() {
    send(ipc.refresh());
  }
  function settings() {
    send(ipc.openSettings());
  }
  function login() {
    send(ipc.settingsState().then(({ scope }) => ipc.startLogin(scope)));
  }
  function toggle(key: CollapseKeyDto, desired?: boolean) {
    const id = JSON.stringify(key);
    const section = [...visible.toDo, ...visible.watching].find((s) => s.key === key.section);
    const collapsed =
      key.kind === "section"
        ? section?.collapsed
        : section?.entries.some(
            (entry) =>
              entry.kind === "group" && entry.group.key === key.group && entry.group.collapsed,
          );
    const current = pendingCollapse.value(id) ?? collapsed;
    const next = desired ?? !current;
    if (next !== current) pendingCollapse.request(id, next, ipc.setCollapsed(key, next));
  }

  let banner: PanelBanner | undefined;
  if (failure) {
    let button: PanelBanner["button"];
    if (failure.kind === "gitHubFailing") {
      button = { label: t("banner.refresh"), onClick: refresh };
    } else if (failure.kind === "loginExpired" || failure.kind === "loginRevoked") {
      button = { label: t("banner.log_in_again"), onClick: login };
    }
    banner = {
      kind: "failure",
      id: failure.kind,
      text: t(
        failureMessages[failure.kind],
        failure.kind === "rateLimited"
          ? { time: formatClockTime(failure.reset, locale) }
          : undefined,
      ),
      button,
    };
  } else if (update) {
    banner = {
      kind: "notice",
      id: "update",
      text: t("banner.update_available", { version: update.version }),
      button: { label: t("banner.download"), onClick: () => open(update.url) },
    };
  }
  const selection = useSelection(visible, input, toggle, banner?.button ? banner.id : undefined);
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
      session.current++;
      setTab("toDo");
    },
    switchTab: () => changeTab(tab === "toDo" ? "watching" : "toDo"),
    openSearch(text) {
      if (text) return search.current?.openWith(query + text);
      setSearchOpen(true);
      input.current?.focus({ preventScroll: true });
    },
  });

  const modifier = currentPlatform() === "macos" ? "⌘" : "Ctrl+";
  const bannerRow = banner && (
    <div className="mx-5 mb-5">
      <Banner
        kind={banner.kind}
        text={banner.text}
        button={
          banner.button && {
            ...banner.button,
            selected: selection.selectedId === banner.id,
            onSelect: () => selection.select(banner.id),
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
  } else if (!visible.toDo.length && !visible.watching.length) {
    if (tree.matchCount === 0 && searchOpen && query.trim() !== "") {
      placeholder = (
        <EmptyState
          icon="search"
          text={t("panel.search.no_match", { query })}
          button={{ label: t("panel.search.close"), onClick: closeSearch }}
        />
      );
    } else if (tree.matchCount === null && lastSuccess !== null) {
      placeholder = (
        <EmptyState
          icon="check"
          text={t(tab === "watching" ? "panel.empty.watching" : "panel.empty.to_do")}
          detail={formatUpdate(lastSuccess, now, t, failureLocale)}
        />
      );
    }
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
        onSelect={selection.select}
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
        shortcuts={{ refresh: `${modifier}R`, settings: `${modifier},` }}
      />
    </div>
  );
}
