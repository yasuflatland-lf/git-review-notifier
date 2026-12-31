// @vitest-environment node
import * as fc from "fast-check";
import { expect, test } from "vitest";
import { joinMessages, joinWith } from "./messageSlots";

test("joinMessages preserves the order of messages and returns null for an empty list", () => {
  const message = fc.string().filter((value) => !value.includes("|"));
  return fc.assert(
    fc.property(fc.array(message, { maxLength: 8 }), (items) => {
      const result = joinMessages("{first}|{next}", items);
      if (items.length === 0) expect(result).toBeNull();
      else expect([result].flat(Infinity).join("")).toBe(items.join("|"));
    }),
  );
});

test("joinWith adds integers and returns null for an empty list", () => {
  return fc.assert(
    fc.property(fc.array(fc.integer(), { maxLength: 8 }), (items) => {
      const result = joinWith(items, (a, b) => a + b);
      expect(result).toBe(items.length === 0 ? null : items.reduce((a, b) => a + b, 0));
    }),
  );
});
