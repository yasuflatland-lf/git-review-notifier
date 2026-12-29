import { useLayoutEffect, useRef } from "react";
import { useIpc } from "@/ipc/IpcProvider";

export function usePanelHeight() {
  const ipc = useIpc();
  const panel = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const element = panel.current;
    if (!element) return;
    const observer = new ResizeObserver(([entry]) => {
      const height = Math.min(610, Math.ceil(entry.contentRect.height));
      if (height > 0) void ipc.resizePanel(height).catch(() => {});
    });
    observer.observe(element);
    return () => observer.disconnect();
  }, [ipc]);
  return panel;
}
