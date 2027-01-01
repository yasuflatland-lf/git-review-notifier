import * as fc from "fast-check";
import { expect, test } from "vitest";
import { selectableIds } from "@/components/SectionList";
import { displayTree } from "@/testing/listArbitraries";
import { currentSelection, nextSelection } from "./nextSelection";

const list = fc.tuple(displayTree(), fc.boolean()).map(([tree, banner]) => {
  const ids = selectableIds(tree, () => true);
  if (banner) ids.unshift("banner");
  return ids;
});
const step = fc.integer({ min: -3, max: 3 });

test("moves by the step, stops at the first id and stays put past the end", () => {
  return fc.assert(
    fc.property(list, step, (ids, s) => {
      for (const [i, selected] of ids.entries()) {
        const target = i + s;
        const expected = target < 0 ? ids[0] : target >= ids.length ? selected : ids[target];
        expect(nextSelection(ids, selected, s)).toBe(expected);
      }
    }),
  );
});

test("keeps the selection in the list or null, with null after a step only for an empty list", () => {
  const keyboardStep = fc.integer({ min: -1, max: 1 });
  return fc.assert(
    fc.property(list, fc.array(keyboardStep, { maxLength: 20, size: "max" }), (ids, steps) => {
      let selected = currentSelection(ids, null);
      expect(selected === null || ids.includes(selected)).toBe(true);
      for (const s of steps) {
        selected = nextSelection(ids, selected, s);
        if (selected === null) expect(ids).toHaveLength(0);
        else expect(ids).toContain(selected);
      }
    }),
  );
});

test("moving down then up returns to every id except the last", () => {
  return fc.assert(
    fc.property(list, (ids) => {
      for (const selected of ids.slice(0, -1)) {
        const down = nextSelection(ids, selected, 1);
        expect(nextSelection(ids, down, -1)).toBe(selected);
      }
    }),
  );
});

test("a new tree keeps a visible selection or falls back to its first row or null", () => {
  return fc.assert(
    fc.property(list, list, (first, second) => {
      const fallback = second.find((id) => id.startsWith("pr:")) ?? null;
      for (const selected of first) {
        expect(currentSelection(second, selected)).toBe(
          second.includes(selected) ? selected : fallback,
        );
      }
    }),
  );
});
