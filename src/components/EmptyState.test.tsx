import { fireEvent, render, screen } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { EmptyState } from "./EmptyState";

test("shows a button only when supplied", () => {
  const { rerender } = render(<EmptyState text="Empty" />);
  expect(screen.getByText("Empty")).toBeTruthy();
  expect(screen.queryByRole("button")).toBeNull();
  const onClick = vi.fn();
  rerender(<EmptyState text="Empty" button={{ label: "Close", onClick }} />);
  fireEvent.click(screen.getByRole("button", { name: "Close" }));
  expect(onClick).toHaveBeenCalledOnce();
});
