import { useCallback, useEffect, useRef, useState } from "react";
import type { PatternPreviewDto } from "@/ipc/generated/PatternPreviewDto";
import type { PatternRuleDto } from "@/ipc/generated/PatternRuleDto";
import { useIpc } from "@/ipc/IpcProvider";

type Pattern = PatternRuleDto & { id: number; accepted: string | null };

export function usePatterns(initial: PatternRuleDto[]) {
  const client = useIpc();
  const [rows, setRows] = useState<Pattern[]>(() =>
    initial.map((rule, id) => ({ ...rule, id, accepted: rule.source })),
  );
  const nextId = useRef(rows.length);
  const [selectedId, select] = useState<number | undefined>(rows[0]?.id);
  const selected = rows.find((row) => row.id === selectedId);
  const [deleted, setDeleted] = useState<{ row: Pattern; index: number; key: number }>();
  const [preview, setPreview] = useState<{ id: number; value: PatternPreviewDto }>();
  const [result, setResult] = useState<PatternPreviewDto>();
  // Pending previews need the latest order and switches even after the page closes.
  const latest = useRef(rows);
  const requests = useRef(new Map<number, symbol>());

  const update = useCallback(
    (next: Pattern[], save = true) => {
      latest.current = next;
      setRows(next);
      if (save) {
        const patterns = next.flatMap(({ kind, accepted, enabled }) =>
          accepted === null ? [] : [{ kind, source: accepted, enabled }],
        );
        client.savePatterns(patterns).catch(console.error);
      }
    },
    [client],
  );

  const id = selected?.id;
  const source = selected?.source;
  useEffect(() => {
    if (id === undefined || source === undefined) return;
    let visible = true;
    const request = Symbol();
    requests.current.set(id, request);
    client
      .previewPattern(source)
      .then((value) => {
        if (requests.current.get(id) !== request) return;
        if (visible) setPreview({ id, value });
        if (value.outcome.kind === "rejected") return;
        if (visible) setResult(value);
        const current = latest.current.find((row) => row.id === id);
        if (current?.source === source && current.accepted !== source) {
          update(
            latest.current.map((row) => (row === current ? { ...row, accepted: source } : row)),
          );
        }
      })
      .catch(console.error);
    return () => {
      visible = false;
    };
  }, [client, id, source, update]);

  function edit(source: string) {
    update(
      latest.current.map((row) => (row.id === selectedId ? { ...row, source } : row)),
      false,
    );
  }

  function add() {
    const id = nextId.current++;
    update(
      [
        ...latest.current,
        { id, source: "", enabled: true, accepted: null, kind: "fillInTemplate" },
      ],
      false,
    );
    select(id);
  }

  function toggle(id: number, enabled: boolean) {
    update(latest.current.map((row) => (row.id === id ? { ...row, enabled } : row)));
  }

  function move(id: number, index: number) {
    const from = latest.current.findIndex((row) => row.id === id);
    if (from < 0 || from === index || index < 0 || index >= latest.current.length) return;
    const next = [...latest.current];
    next.splice(index, 0, ...next.splice(from, 1));
    update(next);
    select(id);
  }

  function remove(index: number) {
    const row = latest.current[index];
    requests.current.delete(row.id);
    setDeleted({ row, index, key: nextId.current++ });
    const next = latest.current.filter((item) => item !== row);
    update(next);
    if (row.id === selectedId) select((next[index] ?? next[index - 1])?.id);
  }

  function undo() {
    if (!deleted) return;
    const next = [...latest.current];
    next.splice(deleted.index, 0, deleted.row);
    update(next);
    select(deleted.row.id);
    setDeleted(undefined);
  }

  return {
    rows,
    selected,
    select,
    edit,
    add,
    toggle,
    move,
    remove,
    deleted,
    dismiss: () => setDeleted(undefined),
    undo,
    preview: preview?.id === id ? preview?.value : undefined,
    result,
  };
}
