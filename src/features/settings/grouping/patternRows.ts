import type { PatternRuleDto } from "@/ipc/generated/PatternRuleDto";

export type Pattern = PatternRuleDto & { id: number };

/** Rows for saved rules, with ids 0, 1, 2, ... */
export function fromRules(rules: readonly PatternRuleDto[]): Pattern[] {
  return rules.map((rule, id) => ({ ...rule, id }));
}

/** What a save sends: the rows in order, without their ids. */
export function toRules(rows: readonly Pattern[]): PatternRuleDto[] {
  return rows.map(({ kind, source, enabled }) => ({ kind, source, enabled }));
}

/** A new enabled row at the end. */
export function append(rows: readonly Pattern[], id: number, source: string): Pattern[] {
  return [...rows, { id, source, enabled: true, kind: "fillInTemplate" }];
}

export function editSource(rows: readonly Pattern[], id: number, source: string): Pattern[] {
  return rows.map((row) => (row.id === id ? { ...row, source } : row));
}

export function setEnabled(rows: readonly Pattern[], id: number, enabled: boolean): Pattern[] {
  return rows.map((row) => (row.id === id ? { ...row, enabled } : row));
}

/** Moves the row to `index`. Returns `rows` itself when the id is unknown or the row is already there. */
export function moveTo(rows: readonly Pattern[], id: number, index: number): readonly Pattern[] {
  const from = rows.findIndex((row) => row.id === id);
  if (from < 0 || from === index) return rows;
  const next = [...rows];
  next.splice(index, 0, ...next.splice(from, 1));
  return next;
}

export function removeAt(
  rows: readonly Pattern[],
  index: number,
): { rows: Pattern[]; removed: Pattern } {
  const next = [...rows];
  const [removed] = next.splice(index, 1);
  return { rows: next, removed };
}

export function restoreAt(rows: readonly Pattern[], removed: Pattern, index: number): Pattern[] {
  const next = [...rows];
  next.splice(index, 0, removed);
  return next;
}

/** The id to select after the selected row at `index` was removed: the next row, else the previous one. */
export function selectionAfterRemoval(rows: readonly Pattern[], index: number): number | undefined {
  return (rows[index] ?? rows[index - 1])?.id;
}
