import * as fc from "fast-check";
import { expect, test } from "vitest";
import type { PatternRuleDto } from "@/ipc/generated/PatternRuleDto";
import {
  accept,
  append,
  editSource,
  fromRules,
  moveTo,
  type Pattern,
  removeAt,
  restoreAt,
  selectionAfterRemoval,
  setEnabled,
  toRules,
} from "./patternRows";

const source = fc.constantFrom("", "PLA-{id}", "OPS-{id} {n}", "{id}");
const rules = fc.array(
  fc.record<PatternRuleDto>({
    kind: fc.constant("fillInTemplate"),
    source,
    enabled: fc.boolean(),
  }),
  { maxLength: 5 },
);
const position = fc.nat();
const operations = fc.array(
  fc.oneof(
    fc.record({ type: fc.constant("append") }),
    fc.record({ type: fc.constant("editSource"), position, source }),
    fc.record({ type: fc.constant("accept"), position, source }),
    fc.record({ type: fc.constant("setEnabled"), position, flag: fc.boolean() }),
    fc.record({ type: fc.constant("moveTo"), position, index: position }),
    fc.record({ type: fc.constant("removeAt"), position }),
    fc.record({ type: fc.constant("restore") }),
  ),
  { maxLength: 30, size: "max" },
);

type ModelRow = { id: number; source: string; accepted: string | null; enabled: boolean };

function checkRows(rows: readonly Pattern[], model: ModelRow[]) {
  expect(rows).toEqual(model.map((row) => ({ ...row, kind: "fillInTemplate" })));
  expect(new Set(rows.map((row) => row.id)).size).toBe(rows.length);
  expect(toRules(rows)).toEqual(
    model
      .filter((row) => row.accepted !== null)
      .map(({ accepted, enabled }) => ({ kind: "fillInTemplate", source: accepted, enabled })),
  );
}

test("the rows follow the model after every operation", () => {
  return fc.assert(
    fc.property(rules, operations, (initial, steps) => {
      let rows: readonly Pattern[] = fromRules(initial);
      const model: ModelRow[] = initial.map(({ source, enabled }, id) => ({
        id,
        source,
        accepted: source,
        enabled,
      }));
      let nextId = model.length;
      let deleted: { index: number; row: ModelRow; removed: Pattern } | undefined;
      checkRows(rows, model);
      for (const step of steps) {
        if (step.type === "append") {
          rows = append(rows, nextId);
          model.push({ id: nextId++, source: "", accepted: null, enabled: true });
        } else if (step.type === "restore") {
          if (!deleted) continue;
          rows = restoreAt(rows, deleted.removed, deleted.index);
          model.splice(deleted.index, 0, deleted.row);
          deleted = undefined;
        } else {
          if (!model.length) continue;
          const index = step.position % model.length;
          const row = model[index];
          switch (step.type) {
            case "editSource":
              rows = editSource(rows, row.id, step.source);
              row.source = step.source;
              break;
            case "accept":
              rows = accept(rows, row.id, step.source);
              if (row.source === step.source) row.accepted = step.source;
              break;
            case "setEnabled":
              rows = setEnabled(rows, row.id, step.flag);
              row.enabled = step.flag;
              break;
            case "moveTo": {
              const target = step.index % model.length;
              rows = moveTo(rows, row.id, target);
              model.splice(index, 1);
              model.splice(target, 0, row);
              break;
            }
            case "removeAt": {
              const result = removeAt(rows, index);
              rows = result.rows;
              model.splice(index, 1);
              deleted = { index, row, removed: result.removed };
              break;
            }
          }
        }
        checkRows(rows, model);
      }
    }),
  );
});

test("removing a row and restoring it gives back the same list", () => {
  return fc.assert(
    fc.property(rules, (initial) => {
      const rows = fromRules(initial);
      for (const index of rows.keys()) {
        const { rows: rest, removed } = removeAt(rows, index);
        expect(removed).toEqual(rows[index]);
        expect(restoreAt(rest, removed, index)).toEqual(rows);
      }
    }),
  );
});

test("moving a row keeps the other rows in their order", () => {
  return fc.assert(
    fc.property(rules, position, (initial, target) => {
      const rows = fromRules(initial);
      expect(moveTo(rows, -1, target)).toBe(rows);
      for (const row of rows) {
        const index = target % rows.length;
        const moved = moveTo(rows, row.id, index);
        if (rows[index] === row) expect(moved).toBe(rows);
        expect(moved[index]).toEqual(row);
        expect(moved.filter((item) => item.id !== row.id)).toEqual(
          rows.filter((item) => item.id !== row.id),
        );
      }
    }),
  );
});

test("accept changes a row only while it still shows the accepted text", () => {
  return fc.assert(
    fc.property(rules, source, source, (initial, draft, answer) => {
      const rows = fromRules(initial);
      expect(accept(rows, -1, answer)).toBe(rows);
      for (const row of rows) {
        const edited = editSource(rows, row.id, draft);
        const next = accept(edited, row.id, answer);
        if (draft !== answer || row.accepted === answer) expect(next).toBe(edited);
        else {
          expect(next).toEqual(
            edited.map((item) => (item.id === row.id ? { ...item, accepted: answer } : item)),
          );
          expect(accept(next, row.id, answer)).toBe(next);
        }
      }
    }),
  );
});

test("after a removal the next row is selected, or the previous one at the end, or none in an empty list", () => {
  return fc.assert(
    fc.property(rules, (initial) => {
      const rows = fromRules(initial);
      for (const index of rows.keys()) {
        const { rows: rest } = removeAt(rows, index);
        expect(selectionAfterRemoval(rest, index)).toBe(rows[index + 1]?.id ?? rows[index - 1]?.id);
      }
    }),
  );
});
