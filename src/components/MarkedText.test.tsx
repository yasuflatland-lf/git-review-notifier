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
