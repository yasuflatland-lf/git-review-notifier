// @vitest-environment node
import * as fc from "fast-check";
import { expect, test } from "vitest";
import { listFixtures } from "@/testing/listFixtures";
import { panelPlaceholder } from "./panelPlaceholder";

const time = 1_700_000_000_000;
const { toDo, watching } = listFixtures().trees.forYou;
const states = fc.record({
  phase: fc.constantFrom("idle", "firstSync", "syncing"),
  hasToDo: fc.boolean(),
  hasWatching: fc.boolean(),
  matchCount: fc.constantFrom(null, 0, 3),
  searchOpen: fc.boolean(),
  query: fc.constantFrom("", " ", "retry"),
  lastSuccess: fc.constantFrom(null, time),
  tab: fc.constantFrom("toDo", "watching"),
});

test("the placeholder follows the order of the checks", () => {
  return fc.assert(
    fc.property(states, ({ hasToDo, hasWatching, ...state }) => {
      const lists = {
        toDo: hasToDo ? [toDo[0]] : [],
        watching: hasWatching ? [watching[0]] : [],
      };
      const { phase, matchCount, searchOpen, query, lastSuccess, tab } = state;
      const checks = [
        { matches: phase === "firstSync", value: { kind: "skeleton" } },
        { matches: hasToDo || hasWatching, value: undefined },
        {
          matches: matchCount === 0 && searchOpen && query.trim() !== "",
          value: { kind: "noMatch" },
        },
        { matches: matchCount === null && lastSuccess !== null, value: { kind: "empty", tab } },
      ];
      expect(panelPlaceholder({ ...state, lists })).toEqual(
        checks.find((check) => check.matches)?.value,
      );
    }),
  );
});

const empty = {
  phase: "idle",
  lists: { toDo: [], watching: [] },
  matchCount: null,
  searchOpen: false,
  query: "",
  lastSuccess: time,
  tab: "toDo",
} satisfies Parameters<typeof panelPlaceholder>[0];

test.each([
  { name: "To do is empty", input: empty, expected: { kind: "empty", tab: "toDo" } },
  {
    name: "Watching is empty",
    input: { ...empty, tab: "watching" },
    expected: { kind: "empty", tab: "watching" },
  },
  {
    name: "the query matches nothing in either tab",
    input: { ...empty, matchCount: 0, searchOpen: true, query: "retry" },
    expected: { kind: "noMatch" },
  },
  {
    name: "first sync in progress",
    input: { ...empty, phase: "firstSync", lastSuccess: null },
    expected: { kind: "skeleton" },
  },
  {
    name: "later sync in progress",
    input: { ...empty, phase: "syncing", lists: { ...empty.lists, toDo } },
    expected: undefined,
  },
] as const)("$name", ({ input, expected }) => {
  expect(panelPlaceholder(input)).toEqual(expected);
});
