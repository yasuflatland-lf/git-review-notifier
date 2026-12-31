import { useState } from "react";
import type { SettingsStateDto } from "@/ipc/generated/SettingsStateDto";
import { usePatternList } from "./PatternsProvider";
import {
  append,
  editSource,
  moveTo,
  type Pattern,
  removeAt,
  restoreAt,
  selectionAfterRemoval,
  setEnabled,
} from "./patternRows";
import { usePatternPreview } from "./usePatternPreview";

export function usePatterns(state: SettingsStateDto) {
  const { rows, change, newId, forget, saveFailure } = usePatternList();
  const [selectedId, select] = useState<number | undefined>(rows[0]?.id);
  const selected = rows.find((row) => row.id === selectedId);
  const [deleted, setDeleted] = useState<{ row: Pattern; index: number }>();
  const { preview, result, clearResult } = usePatternPreview(selected, state);

  function edit(source: string) {
    if (selectedId === undefined) return;
    change((rows) => editSource(rows, selectedId, source), false);
  }

  function add() {
    const id = newId();
    change((rows) => append(rows, id), false);
    select(id);
  }

  function toggle(id: number, enabled: boolean) {
    change((rows) => setEnabled(rows, id, enabled));
  }

  function move(id: number, index: number) {
    change((rows) => {
      const next = moveTo(rows, id, index);
      if (next !== rows) select(id);
      return next;
    });
  }

  function remove(index: number) {
    change((rows) => {
      const { rows: next, removed } = removeAt(rows, index);
      forget(removed.id);
      setDeleted({ row: removed, index });
      if (!next.length) clearResult();
      if (removed.id === selectedId) select(selectionAfterRemoval(next, index));
      return next;
    });
  }

  function undo() {
    if (!deleted) return;
    change((rows) => restoreAt(rows, deleted.row, deleted.index));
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
    preview,
    result,
  };
}
