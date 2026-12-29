import { act, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, test, vi } from "vitest";
import { UndoToast } from "./UndoToast";

afterEach(() => {
  vi.useRealTimers();
});
test("a new callback keeps the original deadline and a new key starts again", () => {
  vi.useFakeTimers();
  const onUndo = vi.fn();
  const onExpire = vi.fn();
  const toast = (key: number) => (
    <UndoToast
      onExpire={onExpire}
      key={key}
      text="Deleted"
      duration={5000}
      onUndo={() => onUndo()}
    />
  );
  const { rerender } = render(toast(1));
  act(() => {
    vi.advanceTimersByTime(4999);
  });
  rerender(toast(1));
  screen.getByRole("button").focus();
  expect(screen.getByRole("status").textContent).toContain("Deleted");
  act(() => {
    vi.advanceTimersByTime(1);
  });
  expect(screen.queryByRole("status")).toBeNull();
  expect(onUndo).not.toHaveBeenCalled();
  expect(onExpire).toHaveBeenCalledWith(true);
  rerender(toast(2));
  screen.getByRole("status");
});
test("keyboard undo dismisses the toast immediately", async () => {
  const user = userEvent.setup();
  const onUndo = vi.fn();
  render(<UndoToast text="Deleted" duration={5000} onUndo={onUndo} />);
  await user.tab();
  expect(document.activeElement).toBe(screen.getByRole("button", { name: "Undo" }));
  await user.keyboard("{Enter}{Enter}");
  expect(onUndo).toHaveBeenCalledOnce();
  expect(screen.queryByRole("status")).toBeNull();
});
