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
