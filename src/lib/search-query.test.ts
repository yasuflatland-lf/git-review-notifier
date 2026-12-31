// @vitest-environment node
import { expect, test } from "vitest";
import { isBlankQuery } from "./search-query";

test.each([
  ["", true],
  ["  ", true],
  ["\t\n", true],
  ["a", false],
  [" a ", false],
] as const)("isBlankQuery(%j) returns %s", (query, expected) => {
  expect(isBlankQuery(query)).toBe(expected);
});
