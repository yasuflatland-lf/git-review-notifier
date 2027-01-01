import { render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
import { Button } from "./Button";

test("defaults to a plain button and keeps an explicit type", () => {
  render(
    <>
      <Button>Default</Button>
      <Button type="submit">Save</Button>
    </>,
  );
  const [plain, save] = screen.getAllByRole("button");
  expect(plain.getAttribute("type")).toBe("button");
  expect(save.getAttribute("type")).toBe("submit");
});

test("the current navigation item uses the row selection instead of the primary button color", () => {
  render(
    <Button variant="nav" aria-current="page">
      General
    </Button>,
  );
  const classes = [...screen.getByRole("button").classList];
  expect(classes).toContain("bg-row-selected-bg");
  expect(classes).toContain("text-row-primary-text");
  expect(classes).toContain("[&>svg]:text-row-secondary-text");
  expect(classes).not.toContain("bg-button-primary-bg");
});
