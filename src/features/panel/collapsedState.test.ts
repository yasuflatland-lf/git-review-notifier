// @vitest-environment node
import { expect, test } from "vitest";
import { listFixtures } from "@/components/listFixtures";
import { collapsedState } from "./collapsedState";

test("finds a collapsed category section", () => {
  const { toDo } = listFixtures().trees.forYou;
  toDo[1].collapsed = true;
  const key = structuredClone({ kind: "section", section: toDo[1].key } as const);
  expect(collapsedState(toDo, key)).toBe(true);
});

test("finds an expanded repository section", () => {
  const { toDo } = listFixtures().trees.byRepository;
  const key = structuredClone({ kind: "section", section: toDo[1].key } as const);
  expect(collapsedState(toDo, key)).toBe(false);
});

test.each(["toDo", "watching"] as const)("finds a collapsed group unique to %s", (tab) => {
  const tree = listFixtures().trees.forYou;
  const section = tab === "toDo" ? tree.toDo[1] : tree.watching[0];
  const entry = section.entries[0];
  if (entry.kind !== "group") throw new Error("Expected a review group");
  entry.group.collapsed = true;
  const key = structuredClone({
    kind: "group",
    section: section.key,
    group: entry.group.key,
  } as const);
  expect(collapsedState([...tree.toDo, ...tree.watching], key)).toBe(true);
});

test("returns undefined for an unknown section", () => {
  const { toDo, watching } = listFixtures().trees.byRepository;
  const key = structuredClone({ kind: "section", section: watching[1].key } as const);
  expect(collapsedState(toDo, key)).toBeUndefined();
});

test("returns false for an unknown group in a known section", () => {
  const { toDo } = listFixtures().trees.forYou;
  const key = structuredClone({ kind: "group", section: toDo[1].key, group: "unknown" } as const);
  expect(collapsedState(toDo, key)).toBe(false);
});
