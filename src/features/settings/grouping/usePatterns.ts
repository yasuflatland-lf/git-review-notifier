import { useEffect, useState } from "react";
import type { PatternPreviewDto } from "@/ipc/generated/PatternPreviewDto";
import type { SettingsStateDto } from "@/ipc/generated/SettingsStateDto";
import { useIpc } from "@/ipc/IpcProvider";
import { send } from "@/ipc/send";
import { type Pattern, usePatternList } from "./PatternsProvider";

export function usePatterns(state: SettingsStateDto) {
  const client = useIpc();
  const { rows, latest, requests, nextId, update, saveFailure } = usePatternList();
  const [selectedId, select] = useState<number | undefined>(rows[0]?.id);
  const selected = rows.find((row) => row.id === selectedId);
  const [deleted, setDeleted] = useState<{ row: Pattern; index: number }>();
  const [preview, setPreview] = useState<{
    id: number;
    source: string;
    value: PatternPreviewDto;
  }>();
  const [result, setResult] = useState<PatternPreviewDto>();
  const id = selected?.id;
  const source = selected?.source;
  // biome-ignore lint/correctness/useExhaustiveDependencies: Each settings push can change the pull requests behind the preview.
  useEffect(() => {
    if (id === undefined || source === undefined) return;
    let visible = true;
    const request = Symbol();
    requests.current.set(id, request);
    send(
      client.previewPattern(source).then((value) => {
        if (requests.current.get(id) !== request) return;
        if (visible) setPreview({ id, source, value });
        if (value.outcome.kind === "rejected") return;
        if (visible) setResult(value);
        const current = latest.current.find((row) => row.id === id);
        if (current?.source === source && current.accepted !== source) {
          update(
            latest.current.map((row) => (row === current ? { ...row, accepted: source } : row)),
          );
        }
      }),
    );
    return () => {
      visible = false;
    };
  }, [client, id, source, update, latest, requests, state]);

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
    if (from < 0 || from === index) return;
    const next = [...latest.current];
    next.splice(index, 0, ...next.splice(from, 1));
    update(next);
    select(id);
  }

  function remove(index: number) {
    const row = latest.current[index];
    requests.current.delete(row.id);
    setDeleted({ row, index });
    const next = latest.current.filter((item) => item !== row);
    update(next);
    if (!next.length) setResult(undefined);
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
    saveFailure,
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
    preview: preview?.id === id ? preview : undefined,
    result,
  };
}
