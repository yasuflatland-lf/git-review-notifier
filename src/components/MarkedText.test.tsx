import { render } from "@testing-library/react";
import { expect, test } from "vitest";
import { MarkedText } from "./MarkedText";

test("slices multiple UTF-16 ranges without losing the surrounding text", () => {
  const text = "A🙂 café!";
  const { container } = render(
    <MarkedText
      text={{
        text,
        ranges: [
          { start: 1, end: 3 },
          { start: 4, end: 8 },
        ],
      }}
    />,
  );
  expect(container.textContent).toBe(text);
  expect(Array.from(container.querySelectorAll("mark"), (m) => m.textContent)).toEqual([
    "🙂",
    "café",
  ]);
});

test("skips an out-of-order range that would repeat text", () => {
  const text = "abcdefghij";
  const { container } = render(
    <MarkedText
      text={{
        text,
        ranges: [
          { start: 5, end: 10 },
          { start: 0, end: 3 },
        ],
      }}
    />,
  );
  expect(container.textContent).toBe(text);
  const marks = container.querySelectorAll("mark");
  expect(marks).toHaveLength(1);
  expect(marks[0].textContent).toBe("fghij");
});
