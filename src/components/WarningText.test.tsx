import { render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
import { WarningText } from "./WarningText";

test("the same status region stays mounted before, during and after a warning", () => {
  const { rerender } = render(<WarningText />);
  const region = screen.getByRole("status");
  expect(region.childNodes).toHaveLength(0);

  rerender(<WarningText>Check this setting</WarningText>);
  expect(screen.getByRole("status")).toBe(region);
  expect(region.textContent).toBe("Check this setting");
  expect(region.querySelector("svg[aria-hidden]")).not.toBeNull();

  rerender(<WarningText />);
  expect(screen.getByRole("status")).toBe(region);
  expect(region.childNodes).toHaveLength(0);
});
