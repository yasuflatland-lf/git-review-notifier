import { render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
import { RowIcon } from "./RowIcon";

test("the icon is hidden from assistive technology", () => {
  render(
    <RowIcon>
      <span>Icon</span>
    </RowIcon>,
  );
  expect(screen.getByText("Icon").parentElement?.getAttribute("aria-hidden")).toBe("true");
});
