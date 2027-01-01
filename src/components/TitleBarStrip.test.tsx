import { render } from "@testing-library/react";
import { expect, test } from "vitest";
import { dragRegions, showWindow } from "@/testing/title-bar";
import { TitleBarStrip } from "./TitleBarStrip";

test.each([
  ["settings", "macos", 1],
  ["settings", "windows", 0],
  ["panel", "macos", 0],
] as const)("the %s window on %s has %i strip", (window, platform, count) => {
  showWindow(window, platform);
  render(<TitleBarStrip />);
  expect(dragRegions()).toHaveLength(count);
});
