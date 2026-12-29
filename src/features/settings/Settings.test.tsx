import { render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
import { Settings } from "./Settings";

test("Settings renders an empty placeholder", () => {
  render(<Settings />);
  expect(screen.getByTestId("settings").hasChildNodes()).toBe(false);
});
