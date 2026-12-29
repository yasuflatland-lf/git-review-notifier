import { render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
import { SettingsPage } from "./SettingsPage";

test("only the body scrolls, keeping the title, tools and description together", () => {
  const { rerender } = render(
    <SettingsPage title="Muted" description="Repositories" tools={<span>Tools</span>}>
      <div>Card</div>
    </SettingsPage>,
  );
  const heading = screen.getByRole("heading", { level: 2, name: "Muted" });
  expect(heading.parentElement?.classList.contains("min-h-34")).toBe(true);
  const header = heading.closest("header");
  expect(header?.contains(screen.getByText("Tools"))).toBe(true);
  expect(header?.contains(screen.getByText("Repositories"))).toBe(true);
  expect(header?.nextElementSibling?.classList.contains("overflow-y-auto")).toBe(true);
  expect(header?.nextElementSibling?.contains(screen.getByText("Card"))).toBe(true);
  rerender(<SettingsPage title="General">Settings</SettingsPage>);
  expect(header?.textContent).toBe("General");
});
