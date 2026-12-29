import { fireEvent, render, screen } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { SectionHeader } from "./SectionHeader";

test("exposes the muted section count and waits for the caller to expand it", () => {
  const onToggle = vi.fn();
  render(
    <SectionHeader name="acme/web" count={0} selected muted collapsed onToggle={onToggle}>
      Hidden
    </SectionHeader>,
  );
  expect(screen.getByRole("heading").className).toContain("backdrop-blur-21");
  const button = screen.getByRole("button", { name: /acme\/web Muted .* 0/ });
  expect(button.className).toContain("bg-row-selected-bg");
  fireEvent.click(button);
  expect(onToggle).toHaveBeenCalledOnce();
  expect(screen.queryByText("Hidden")).toBeNull();
});
