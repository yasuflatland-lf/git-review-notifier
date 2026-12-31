import { useRef } from "react";
import { useIpc } from "@/ipc/IpcProvider";
import { send } from "@/ipc/send";

export function usePanelVisit(closeSearch: () => void): {
  /** Opens the URL once at a time. Closes the panel afterwards unless the visit ended first. */
  open: (url: string) => void;
  /** Ends the visit, closes the search and sends `panelClosed`. */
  close: () => void;
  /** Ends the visit without closing. The window focus handler calls it. */
  restart: () => void;
} {
  const ipc = useIpc();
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
  function restart() {
    session.current++;
  }
  function close() {
    restart();
    closeSearch();
    send(ipc.panelClosed());
  }
  return { open, close, restart };
}
