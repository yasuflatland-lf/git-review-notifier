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

test("a template with both slots keeps every item exactly once", () => {
  const literal = fc.string().filter((s) => !s.includes("\x01") && !/[{}]/.test(s));
  return fc.assert(
    fc.property(
      literal,
      literal,
      literal,
      fc.boolean(),
      fc.integer({ min: 0, max: 8 }),
      (a, b, c, reversed, length) => {
        const template = reversed ? `${a}{next}${b}{first}${c}` : `${a}{first}${b}{next}${c}`;
        const items = Array.from({ length }, (_, i) => `\x01${i}\x01`);
        const result = [joinMessages(template, items)].flat(Infinity);
        for (const item of items) expect(result.filter((part) => part === item)).toHaveLength(1);
      },
    ),
  );
});
