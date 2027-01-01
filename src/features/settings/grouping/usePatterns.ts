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

type Outcome = { id: number; source: string; kind: "added" | "saved" };

export function usePatterns(state: SettingsStateDto) {
  const { rows, change, confirm: save, newId, saveFailure } = usePatternList();
  // An id that no row has belongs to a new pattern, which keeps the id once it is added.
  const [selectedId, setSelectedId] = useState<number | undefined>(rows[0]?.id);
  // Undefined until the viewer types, so that the field follows the saved text.
  const [typed, setTyped] = useState<string>();
  const [previousId, setPreviousId] = useState<number>();
  const [confirming, setConfirming] = useState(false);
  const [outcome, setOutcome] = useState<Outcome>();
  const [deleted, setDeleted] = useState<{ row: Pattern; index: number }>();
  const open = selectedId !== undefined;
  const selected = rows.find((row) => row.id === selectedId);
  const isNew = open && !selected;
  const draft = typed ?? selected?.source ?? "";
  const blank = draft.trim() === "";
  const { preview, result, clearResult } = usePatternPreview(
    open ? { id: selectedId, source: draft } : undefined,
    state,
  );
  const changed = draft !== selected?.source;
  const canConfirm =
    !blank &&
    !confirming &&
    changed &&
    preview?.source === draft &&
    preview.value.outcome.kind !== "rejected";

  /** Selects the row and drops the draft. A row that is already selected keeps its draft. */
  function show(row: Pattern | undefined) {
    if (row && row.id === selectedId) return;
    setSelectedId(row?.id);
    setTyped(undefined);
    setOutcome(undefined);
    if (!row) clearResult();
  }

  function edit(source: string) {
    setTyped(source);
    setOutcome(undefined);
  }

  function add() {
    if (isNew) return;
    setPreviousId(selectedId);
    setSelectedId(newId());
    setTyped(undefined);
    setOutcome(undefined);
    clearResult();
  }

  function cancel() {
    if (selected) setTyped(undefined);
    else show(rows.find((row) => row.id === previousId) ?? rows[0]);
  }

  async function confirm() {
    if (!canConfirm || selectedId === undefined) return;
    const id = selectedId;
    setConfirming(true);
    const saved = await save((rows) =>
      isNew ? append(rows, id, draft) : editSource(rows, id, draft),
    );
    setConfirming(false);
    if (saved) setOutcome({ id, source: draft, kind: isNew ? "added" : "saved" });
  }

  function toggle(id: number, enabled: boolean) {
    change((rows) => setEnabled(rows, id, enabled));
  }

  function move(id: number, index: number) {
    change((rows) => {
      const next = moveTo(rows, id, index);
      if (next !== rows) show(next[index]);
      return next;
    });
  }

  function remove(index: number) {
    change((rows) => {
      const { rows: next, removed } = removeAt(rows, index);
      setDeleted({ row: removed, index });
      if (removed.id === selectedId) {
        const id = selectionAfterRemoval(next, index);
        show(next.find((row) => row.id === id));
      }
      return next;
    });
  }

  function undo() {
    if (!deleted) return;
    change((rows) => restoreAt(rows, deleted.row, deleted.index));
    show(deleted.row);
    setDeleted(undefined);
  }

  return {
    rows,
    saveFailure,
    selected,
    isNew,
    open,
    draft,
    blank,
    canConfirm,
    canCancel: !confirming && (isNew || changed),
    outcome: outcome?.id === selectedId && outcome?.source === draft ? outcome.kind : undefined,
    select: (id: number) => show(rows.find((row) => row.id === id)),
    edit,
    add,
    cancel,
    confirm,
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
