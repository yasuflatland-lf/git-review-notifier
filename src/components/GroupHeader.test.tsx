import { fireEvent, render, screen, within } from "@testing-library/react";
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
  expect(button.textContent?.trim()).toBe(heading);
  expect(button.querySelector('[data-slot="count"]')).toBeNull();
});

test("draws the shared repository only when supplied", () => {
  const props = { groupKey: "PLA-482", count: 7, selected: true, onToggle: vi.fn() };
  const { rerender } = render(
    <GroupHeader {...props} collapsed repository={null}>
      Hidden
    </GroupHeader>,
  );
  fireEvent.click(screen.getByRole("button", { name: "PLA-482 7 PRs" }));
  expect(props.onToggle).toHaveBeenCalledOnce();
  expect(screen.queryByText("Hidden")).toBeNull();
  rerender(
    <GroupHeader {...props} collapsed={false} repository={{ owner: "acme", name: "api" }}>
      Visible
    </GroupHeader>,
  );
  const button = screen.getByRole("button", { name: "PLA-482 7 PRs acme/api" });
  expect(button.hasAttribute("data-selected")).toBe(true);
  expect(button.querySelector('[data-slot="tag"]')?.textContent).toBe("7 PRs");
  expect(screen.getByText("Visible")).toBeTruthy();
});

test("names the progress, key, count tag and repository in reading order", () => {
  const props = {
    groupKey: "PLA-482",
    count: 3,
    repository: { owner: "acme", name: "api" },
    collapsed: true,
    selected: false,
    onToggle: vi.fn(),
    children: "Hidden",
  };
  const { rerender } = render(
    <GroupHeader {...props} progress={{ kind: "reviewed", done: 1, total: 3 }} />,
  );
  const button = screen.getByRole("button", { name: "1 of 3 reviewed PLA-482 3 PRs acme/api" });
  const pie = within(button).getByRole("img", { name: "1 of 3 reviewed" });
  expect(button.querySelector('[data-slot="tag"]')?.textContent).toBe("3 PRs");
  expect(within(button).queryByText("3")).toBeNull();
  fireEvent.click(pie);
  expect(props.onToggle).toHaveBeenCalledOnce();

  rerender(<GroupHeader {...props} progress={null} count={1} />);
  const plain = screen.getByRole("button", { name: "PLA-482 1 PR acme/api" });
  expect(within(plain).queryByRole("img")).toBeNull();
});
