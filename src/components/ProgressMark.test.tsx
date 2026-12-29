import { render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
import { ProgressMark } from "./ProgressMark";

test("names the activity without reporting a percentage", () => {
  render(<ProgressMark label="Waiting" />);
  expect(screen.getByRole("progressbar", { name: "Waiting" }).hasAttribute("aria-valuenow")).toBe(
    false,
  );
});
