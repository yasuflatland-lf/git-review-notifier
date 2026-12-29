import { render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
import { Panel } from "./Panel";

test("Panel renders an empty placeholder", () => {
  render(<Panel />);
  expect(screen.getByTestId("panel").hasChildNodes()).toBe(false);
});
