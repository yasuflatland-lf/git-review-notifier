import { type ReactNode, useEffect, useState } from "react";
import { Login } from "@/features/onboarding/Login";
import { I18nProvider } from "@/i18n";
import type { PanelStateDto } from "@/ipc/generated/PanelStateDto";
import { useIpc } from "@/ipc/IpcProvider";
import { observe } from "@/ipc/observe";
import { send } from "@/ipc/send";
import { useDarkAppearance } from "@/lib/useDarkAppearance";
import { PanelList } from "./PanelList";
import { usePanelHeight } from "./usePanelHeight";
import { usePanelKeys } from "./usePanelKeys";

function WaitingPanel() {
  const ipc = useIpc();
  usePanelKeys(() => send(ipc.panelClosed()));
  return null;
}

export function Panel() {
  const ipc = useIpc();
  const [state, setState] = useState<PanelStateDto>();
  useDarkAppearance(state?.darkAppearance);
  const panel = usePanelHeight();
  const [now, setNow] = useState(Date.now);
  useEffect(() => {
    const updateTime = () => setNow(Date.now());
    const timer = setInterval(updateTime, 60_000);
    window.addEventListener("focus", updateTime);

    function receiveState(next: PanelStateDto) {
      updateTime();
      setState(next);
    }
    const unsubscribe = observe(
      () => ipc.panelState(),
      (listener) => ipc.onPanelState(listener),
      receiveState,
    );
    return () => {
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
