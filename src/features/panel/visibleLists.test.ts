// @vitest-environment node
import * as fc from "fast-check";
import { expect, test } from "vitest";
import { displayTree } from "@/testing/listArbitraries";
import { visibleLists } from "./visibleLists";

test("search shows both lists and closing it shows only the selected tab", () => {
  return fc.assert(
    fc.property(displayTree(), (tree) => {
      const { toDo, watching } = tree;
      for (const tab of ["toDo", "watching"] as const) {
        expect(visibleLists(tree, tab, true)).toEqual({ toDo, watching });
        const closed = visibleLists(tree, tab, false);
        expect(closed[tab]).toEqual(tree[tab]);
        expect(closed[tab === "toDo" ? "watching" : "toDo"]).toEqual([]);
      }
    }),
  );
});
