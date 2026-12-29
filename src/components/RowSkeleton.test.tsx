import { render } from "@testing-library/react";
import { expect, test } from "vitest";
import { RowSkeleton } from "./RowSkeleton";

test("hides the placeholder row from assistive technology", () => {
  const { container } = render(<RowSkeleton />);
  expect(container.querySelector('[aria-hidden="true"] [data-slot="skeleton"]')).toBeTruthy();
});
