import { fireEvent, render, screen } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { GroupHeader } from "./GroupHeader";

test("omits the badge when the heading includes the count", () => {
  const heading = "3 pull requests group under PLA-482";
  render(
    <GroupHeader groupKey={heading} collapsed repository={null} selected={false} onToggle={vi.fn()}>
      Hidden
    </GroupHeader>,
  );
  const button = screen.getByRole("button", { name: heading });
  expect(button.querySelector(".bg-heading-count-bg")).toBeNull();
});

test("draws the shared repository only when supplied", () => {
  const props = { groupKey: "PLA-482", count: 7, selected: true, onToggle: vi.fn() };
  const { rerender } = render(
    <GroupHeader {...props} collapsed repository={null}>
      Hidden
    </GroupHeader>,
  );
  fireEvent.click(screen.getByRole("button", { name: "PLA-482 7" }));
  expect(props.onToggle).toHaveBeenCalledOnce();
  expect(screen.queryByText("Hidden")).toBeNull();
  rerender(
    <GroupHeader {...props} collapsed={false} repository={{ owner: "acme", name: "api" }}>
      Visible
    </GroupHeader>,
  );
  expect(screen.getByRole("button", { name: "PLA-482 7 acme/api" }).className).toContain(
    "bg-row-selected-bg",
  );
  const count = screen.getByText("7");
  expect(count.classList.contains("font-normal")).toBe(true);
  expect(count.classList.contains("bg-count-pill-selected-bg")).toBe(true);
  expect(screen.getByText("Visible")).toBeTruthy();
});
