import { useLayoutEffect, useRef } from "react";
import { useIpc } from "@/ipc/IpcProvider";
import { send } from "./send";

export function usePanelHeight() {
  const ipc = useIpc();
  const panel = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const element = panel.current;
    if (!element) return;
    const observer = new ResizeObserver(([entry]) => {
      const height = Math.min(610, Math.ceil(entry.contentRect.height));
      if (height > 0) send(ipc.resizePanel(height));
    });
    observer.observe(element);
    return () => observer.disconnect();
  }, [ipc]);
  return panel;
}
