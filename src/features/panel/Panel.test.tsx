import { render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
import { Panel } from "./Panel";

test("Panel fills the window with a solid rounded placeholder", () => {
  render(<Panel />);
  const panel = screen.getByTestId("panel");
  expect(panel.hasChildNodes()).toBe(false);
  expect(Array.from(panel.classList)).toEqual(
    expect.arrayContaining(["h-screen", "overflow-hidden", "rounded-13", "bg-panel-solid-bg"]),
  );
});
