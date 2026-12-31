// @vitest-environment node
import * as fc from "fast-check";
import { expect, test } from "vitest";
import { splitByRanges, type TextRange } from "./split-by-ranges";

const unit = fc.oneof(
  fc.integer({ min: 0, max: 0x7f }),
  fc.integer({ min: 0, max: 0xffff }),
  fc.integer({ min: 0xd800, max: 0xdfff }),
  fc.integer({ min: 0x10000, max: 0x10ffff }),
);
const anyText = fc.array(unit).map((units) => String.fromCodePoint(...units));

const arbitraryRanges = anyText.chain((text) => {
  const offset = fc.integer({ min: -5, max: text.length + 5 });
  return fc.record({
    text: fc.constant(text),
    ranges: fc.array(fc.record({ start: offset, end: offset }), { maxLength: 8 }),
  });
});

const validRanges = anyText.chain((text) =>
  fc
    .uniqueArray(fc.integer({ min: 0, max: text.length }), {
      maxLength: Math.min(16, text.length + 1),
    })
    .map((points) => {
      const cuts = [...points].sort((a, b) => a - b);
      const ranges: TextRange[] = [];
      for (let i = 0; i + 1 < cuts.length; i += 2) {
        ranges.push({ start: cuts[i], end: cuts[i + 1] });
      }
      return { text, ranges };
    }),
);

test("joining the parts restores the original text", () => {
  return fc.assert(
    fc.property(arbitraryRanges, ({ text, ranges }) => {
      const parts = splitByRanges(text, ranges);
      expect(parts.map((part) => part.text).join("")).toBe(text);
    }),
  );
});

test("parts are non-empty slices in order with no adjacent unmarked parts", () => {
  return fc.assert(
    fc.property(arbitraryRanges, ({ text, ranges }) => {
      const parts = splitByRanges(text, ranges);
      for (const [index, part] of parts.entries()) {
        expect(part.text.length).toBeGreaterThan(0);
        expect(text.slice(part.start, part.start + part.text.length)).toBe(part.text);
        if (index > 0) {
          const previous = parts[index - 1];
          expect(part.start).toBeGreaterThan(previous.start);
          expect(previous.marked || part.marked).toBe(true);
        }
      }
    }),
  );
});

test("each valid range yields its own marked slice in order", () => {
  return fc.assert(
    fc.property(validRanges, ({ text, ranges }) => {
      const marked = splitByRanges(text, ranges).filter((part) => part.marked);
      expect(marked.map((part) => part.text)).toEqual(
        ranges.map((range) => text.slice(range.start, range.end)),
      );
    }),
  );
});

test("without ranges the whole text is unmarked and empty text has no parts", () => {
  return fc.assert(
    fc.property(anyText, (text) => {
      expect(splitByRanges(text, [])).toEqual(
        text.length === 0 ? [] : [{ text, start: 0, marked: false }],
      );
    }),
  );
});

const sortedRanges = arbitraryRanges.map(({ text, ranges }) => ({
  text,
  ranges: [...ranges].sort((a, b) => a.start - b.start),
}));

test("with ranges sorted by start, a code unit is marked exactly when a range covers it", () => {
  return fc.assert(
    fc.property(sortedRanges, ({ text, ranges }) => {
      const parts = splitByRanges(text, ranges);
      for (let i = 0; i < text.length; i++) {
        const part = parts.find(({ start, text }) => start <= i && i < start + text.length);
        expect(part?.marked).toBe(ranges.some(({ start, end }) => start <= i && i < end));
      }
    }),
  );
});
