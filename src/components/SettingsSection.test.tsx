import { render, screen, within } from "@testing-library/react";
import { expect, test } from "vitest";
import { SettingsSection } from "./SettingsSection";

test("labels the section with its heading and puts the note before the content", () => {
  render(
    <SettingsSection heading="Repositories" note="Sends nothing">
      <div>Card</div>
    </SettingsSection>,
  );
  const section = screen.getByRole("region", { name: "Repositories" });
  within(section).getByRole("heading", { level: 3, name: "Repositories" });
  expect(section.textContent).toBe("RepositoriesSends nothingCard");
});
