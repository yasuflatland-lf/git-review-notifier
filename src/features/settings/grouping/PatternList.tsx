import { GripVertical, Plus, Trash2 } from "lucide-react";
import {
  type RefObject,
  useEffect,
  useEffectEvent,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import { Button } from "@/components/Button";
import { Caption } from "@/components/Caption";
import { Card } from "@/components/Card";
import { EmptyState } from "@/components/EmptyState";
import { ToggleRow } from "@/components/ToggleRow";
import { UndoToast } from "@/components/UndoToast";
import { useT } from "@/i18n";
import type { usePatterns } from "./usePatterns";

type Props = {
  patterns: ReturnType<typeof usePatterns>;
  addButton: RefObject<HTMLButtonElement | null>;
  onAdd: () => void;
};

export function PatternList({ patterns, addButton, onAdd }: Props) {
  const t = useT();
  const { rows, selected, select, toggle, move, remove, deleted, dismiss, undo } = patterns;
  const [drag, setDrag] = useState<{ id: number; pointer: number }>();
  const current = useRef<HTMLButtonElement>(null);
  const focus = useRef<HTMLElement | boolean>(false);

  useLayoutEffect(() => {
    if (!focus.current) return;
    const target = focus.current === true ? (current.current ?? addButton.current) : focus.current;
    target?.focus();
    focus.current = false;
  });

  const reorder = useEffectEvent(move);
  useEffect(() => {
    if (!drag) return;
    const { id, pointer } = drag;
    function follow(event: PointerEvent) {
      if (event.pointerId !== pointer) return;
      const target = document.elementFromPoint?.(event.clientX, event.clientY) ?? event.target;
      const row = target instanceof Element && target.closest<HTMLElement>("[data-pattern-index]");
      if (row) reorder(id, Number(row.dataset.patternIndex));
    }
    function end(event: PointerEvent) {
      if (event.pointerId !== pointer) return;
      current.current?.focus();
      setDrag(undefined);
    }
    window.addEventListener("pointermove", follow);
    window.addEventListener("pointerup", end);
    window.addEventListener("pointercancel", end);
    return () => {
      window.removeEventListener("pointermove", follow);
      window.removeEventListener("pointerup", end);
      window.removeEventListener("pointercancel", end);
    };
  }, [drag]);

  return (
    <div className="space-y-8">
      <Card>
        {rows.length === 0 && <EmptyState text={t("settings.grouping.empty")} />}
        {rows.map((row, index) => {
          const active = selected === row;
          return (
            <fieldset
              aria-label={row.source}
              key={row.id}
              data-pattern-index={index}
              aria-current={active || undefined}
              className="min-w-0 aria-[current=true]:bg-pattern-row-selected-bg"
              onKeyDown={(event) => {
                if (!event.altKey || (event.key !== "ArrowUp" && event.key !== "ArrowDown")) return;
                event.preventDefault();
                const to = index + (event.key === "ArrowUp" ? -1 : 1);
                if (to < 0 || to >= rows.length) return;
                focus.current = event.target as HTMLElement;
                move(row.id, to);
              }}
            >
              <ToggleRow
                beforeName={
                  <Button
                    variant="handle"
                    aria-label={t("settings.grouping.drag")}
                    aria-keyshortcuts="Alt+ArrowUp Alt+ArrowDown"
                    onClick={(event) => {
                      event.currentTarget.focus();
                      select(row.id);
                    }}
                    onPointerDown={(event) => {
                      if (event.button !== 0) return;
                      select(row.id);
                      setDrag({ id: row.id, pointer: event.pointerId });
                    }}
                  >
                    <GripVertical aria-hidden />
                  </Button>
                }
                name={
                  <Button
                    variant="row"
                    ref={active ? current : undefined}
                    onClick={(event) => {
                      event.currentTarget.focus();
                      select(row.id);
                    }}
                  >
                    <span className="truncate">{row.source}</span>
                  </Button>
                }
                value={row.enabled}
                onChange={(enabled) => toggle(row.id, enabled)}
                afterSwitch={
                  <Button
                    variant="ghost"
                    size="icon"
                    aria-label={t("settings.grouping.delete")}
                    onClick={() => {
                      focus.current = true;
                      remove(index);
                    }}
                  >
                    <Trash2 aria-hidden />
                  </Button>
                }
              />
            </fieldset>
          );
        })}
      </Card>
      <div className="flex items-center gap-13">
        <Caption className="min-w-1 flex-1">{t("settings.grouping.description")}</Caption>
        <Button ref={addButton} size="sm" onClick={onAdd}>
          <Plus aria-hidden />
          {t("settings.grouping.add")}
        </Button>
      </div>
      {deleted && (
        <div className="fixed bottom-13 z-10">
          <UndoToast
            key={deleted.row.id}
            text={t("settings.grouping.deleted")}
            duration={5000}
            onExpire={(focused) => {
              focus.current = focused;
              dismiss();
            }}
            onUndo={() => {
              focus.current = true;
              undo();
            }}
          />
        </div>
      )}
    </div>
  );
}
