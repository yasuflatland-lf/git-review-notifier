import { fireEvent, render, screen, within } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { CollapsibleHeading } from "./CollapsibleHeading";

test("draws both variants in reading order", () => {
  for (const [variant, level] of [
    ["section", 2],
    ["group", 3],
  ] as const) {
    const onToggle = vi.fn();
    const { unmount } = render(
      <CollapsibleHeading
        variant={variant}
        beforeLabel={<span>Progress</span>}
        label="Label"
        beforeCount="Before"
        count={7}
        afterCount="After"
        collapsed
        selected
        onToggle={onToggle}
      >
        Hidden
      </CollapsibleHeading>,
    );
    const heading = screen.getByRole("heading", { level });
    const button = within(heading).getByRole("button", { name: "Progress Label Before 7 After" });
    const progress = within(button).getByText("Progress");
    expect(progress.previousElementSibling?.matches("svg[aria-hidden=true]")).toBe(true);
    expect(progress.nextElementSibling).toBe(within(button).getByText("Label"));
    expect(button.getAttribute("aria-expanded")).toBe("false");
    expect(button.hasAttribute("data-selected")).toBe(true);
    fireEvent.click(button);
    expect(onToggle).toHaveBeenCalledOnce();
    expect(screen.queryByText("Hidden")).toBeNull();
    unmount();
  }
});

test.each(["section", "group"] as const)(
  "%s has a full-size heading and plain count",
  (variant) => {
    render(
      <CollapsibleHeading
        variant={variant}
        label="Label"
        count={6}
        collapsed
        selected={false}
        onToggle={vi.fn()}
      >
        Hidden
      </CollapsibleHeading>,
    );
    const button = screen.getByRole("button");
    expect(button.className).toContain("text-13");
    expect(button.className).toContain(variant === "section" ? "font-bold" : "font-semibold");
    expect(button.className).toContain("min-h-34");
    const count = button.querySelector('[data-slot="count"]');
    expect(count?.textContent).toBe("6");
    expect(count?.className).not.toMatch(/\bbg-/);
  },
);
