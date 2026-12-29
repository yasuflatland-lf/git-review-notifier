import { type ReactNode, useEffect, useState } from "react";
import { useT } from "@/i18n";
import { Button } from "./Button";

type Props = { text: ReactNode; onUndo: () => void; duration: number };

export function UndoToast({ text, onUndo, duration }: Props) {
  const t = useT();
  const [visible, setVisible] = useState(true);
  useEffect(() => {
    if (!visible) return;
    const timer = setTimeout(() => setVisible(false), duration);
    return () => clearTimeout(timer);
  }, [duration, visible]);
  if (!visible) return null;
  return (
    <div
      role="status"
      className="flex w-fit items-center gap-13 rounded-8 bg-panel-solid-bg px-13 py-5 text-13 shadow-tabs-active inset-ring-1 inset-ring-panel-border"
    >
      {text}
      <Button
        size="sm"
        onClick={() => {
          setVisible(false);
          onUndo();
        }}
      >
        {t("settings.grouping.undo")}
      </Button>
    </div>
  );
}
