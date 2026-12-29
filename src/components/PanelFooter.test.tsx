import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { PanelFooter } from "./PanelFooter";

const props = {
  now: 60000,
  syncing: false,
  onRefresh: vi.fn(),
  onSettings: vi.fn(),
  shortcuts: { refresh: "Ctrl R", settings: "Ctrl ," },
};
test("shows sync independently from the last update and changes copy at one minute", () => {
  const { rerender } = render(<PanelFooter {...props} lastUpdate={null} syncing />);
  expect(screen.queryByText(/Updated/)).toBeNull();
  expect(
    screen.getByRole("progressbar", { name: "Syncing" }).classList.contains("animate-spin"),
  ).toBe(true);
  rerender(<PanelFooter {...props} lastUpdate={1} />);
  expect(screen.queryByRole("progressbar")).toBeNull();
  screen.getByText("Updated just now");
  rerender(<PanelFooter {...props} lastUpdate={0} />);
  screen.getByText("Updated 1m ago");
});
test("a failed fetch shows local 24-hour time until updates resume", () => {
  const lastUpdate = new Date(2026, 11, 30, 12, 4).getTime();
  const times = { lastUpdate, now: lastUpdate + 60_000 };
  const { rerender } = render(<PanelFooter {...props} {...times} failureLocale="en" />);
  screen.getByText("Last updated 12:04");
  rerender(<PanelFooter {...props} {...times} />);
  screen.getByText("Updated 1m ago");
});
test("both shortcuts are shown and actions are keyboard accessible", async () => {
  const user = userEvent.setup();
  render(<PanelFooter {...props} lastUpdate={null} />);
  expect(screen.getByRole("contentinfo").classList.contains("flex-wrap")).toBe(true);
  for (const shortcut of Object.values(props.shortcuts)) {
    const label = screen.getByText(shortcut);
    expect(label.classList.contains("font-sans")).toBe(true);
    expect(label.classList.contains("text-row-faint-text")).toBe(true);
  }
  await user.tab();
  await user.keyboard("{Enter}");
  await user.tab();
  await user.keyboard(" ");
  expect(props.onRefresh).toHaveBeenCalledOnce();
  expect(props.onSettings).toHaveBeenCalledOnce();
});
