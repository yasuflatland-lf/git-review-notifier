import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { Banner } from "./Banner";

test("a notice announces a status without an action", () => {
  render(<Banner kind="notice" text="Limited" />);
  expect(screen.getByRole("status").textContent).toBe("Limited");
  expect(screen.queryByRole("button")).toBeNull();
});
test("a notice can offer an action", async () => {
  const user = userEvent.setup();
  const onClick = vi.fn();
  render(<Banner kind="notice" text="Limited" button={{ label: "Details", onClick }} />);
  await user.click(screen.getByRole("button", { name: "Details" }));
  expect(onClick).toHaveBeenCalledOnce();
});
test("a failure announces an alert and offers a keyboard action", async () => {
  const user = userEvent.setup();
  const onClick = vi.fn();
  render(<Banner kind="failure" text="Offline" button={{ label: "Retry", onClick }} />);
  expect(screen.getByRole("alert").classList.contains("bg-alert-failure-bg")).toBe(true);
  await user.tab();
  await user.keyboard(" ");
  expect(onClick).toHaveBeenCalledOnce();
});
