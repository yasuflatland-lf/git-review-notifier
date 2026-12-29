import { render } from "@testing-library/react";
import { expect, test } from "vitest";
import { listFixtures } from "./listFixtures";
import { SequenceTag } from "./SequenceTag";

const { wire, rotate } = listFixtures();
test.each([
  [wire, "3/3"],
  [rotate, "2"],
] as const)("shows the supplied sequence for %s", (row, label) => {
  const { container } = render(row.sequence && <SequenceTag sequence={row.sequence} />);
  expect(container.textContent).toBe(label);
  expect(container.firstElementChild?.className).toContain(
    "in-data-selected:bg-sequence-tag-selected-bg",
  );
});
