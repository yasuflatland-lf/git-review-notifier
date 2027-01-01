import { render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
import { SettingsPage } from "./SettingsPage";

test("keeps the title and tools in the header and the content after it", () => {
  const { rerender } = render(
    <SettingsPage title="Muted" tools={<span>Tools</span>}>
      <div>Card</div>
    </SettingsPage>,
  );
  const header = screen.getByRole("heading", { level: 2, name: "Muted" }).closest("header");
  expect(header?.textContent).toBe("MutedTools");
  expect(header?.nextElementSibling?.contains(screen.getByText("Card"))).toBe(true);
  rerender(<SettingsPage title="General">Settings</SettingsPage>);
  expect(header?.textContent).toBe("General");
});

test("double-clicking the title to zoom the window does not select its text", () => {
  render(<SettingsPage title="General">content</SettingsPage>);
  expect(screen.getByRole("heading", { name: "General" }).classList).toContain("select-none");
});
