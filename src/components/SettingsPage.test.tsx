import { render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
import { SettingsPage } from "./SettingsPage";

test("keeps the title, tools and description in the header and the content after it", () => {
  const { rerender } = render(
    <SettingsPage title="Muted" description="Repositories" tools={<span>Tools</span>}>
      <div>Card</div>
    </SettingsPage>,
  );
  const heading = screen.getByRole("heading", { level: 2, name: "Muted" });
  const header = heading.closest("header");
  expect(header?.contains(screen.getByText("Tools"))).toBe(true);
  expect(header?.contains(screen.getByText("Repositories"))).toBe(true);
  expect(header?.nextElementSibling?.contains(screen.getByText("Card"))).toBe(true);
  rerender(<SettingsPage title="General">Settings</SettingsPage>);
  expect(header?.textContent).toBe("General");
});
