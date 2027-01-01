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
  expect(screen.getByRole("progressbar", { name: "Updating..." })).toBeTruthy();
  rerender(<PanelFooter {...props} lastUpdate={1} />);
  expect(screen.queryByRole("progressbar")).toBeNull();
  screen.getByText("Updated just now");
  rerender(<PanelFooter {...props} lastUpdate={0} />);
  screen.getByText("Updated 1m ago");
});
test.each([undefined, "en"])(
  "a sync replaces the time until it ends, with failure locale %s",
  (failureLocale) => {
    const time = failureLocale ? /^Last updated/ : "Updated 1m ago";
    const footer = (syncing: boolean) => (
      <PanelFooter {...props} lastUpdate={0} failureLocale={failureLocale} syncing={syncing} />
    );
    const { container, rerender } = render(footer(true));
    expect(screen.getByText("Updating...").closest("[aria-hidden]")).not.toBeNull();
    expect(screen.getAllByRole("progressbar", { name: "Updating..." })).toHaveLength(1);
    expect(screen.queryByText(time)).toBeNull();
    expect(container.querySelector(".lucide-clock, .lucide-triangle-alert")).toBeNull();
    rerender(footer(false));
    screen.getByText(time);
    expect(screen.queryByText("Updating...")).toBeNull();
    expect(screen.queryByRole("progressbar")).toBeNull();
  },
);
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
  expect(screen.getByRole("contentinfo")).toBeTruthy();
  for (const shortcut of Object.values(props.shortcuts)) {
    expect(screen.getByText(shortcut)).toBeTruthy();
  }
  await user.tab();
  await user.keyboard("{Enter}");
  await user.tab();
  await user.keyboard(" ");
  expect(props.onRefresh).toHaveBeenCalledOnce();
  expect(props.onSettings).toHaveBeenCalledOnce();
});
