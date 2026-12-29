import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { SelectRow } from "./SelectRow";

test("the labelled trigger opens and selects an option with the keyboard", async ({
  onTestFinished,
}) => {
  HTMLElement.prototype.scrollIntoView = vi.fn();
  onTestFinished(() => {
    Reflect.deleteProperty(HTMLElement.prototype, "scrollIntoView");
  });
  const user = userEvent.setup();
  const onChange = vi.fn();
  const props = {
    name: "Language",
    options: [
      { value: "en", label: "English" },
      { value: "fr", label: "French" },
    ],
    onChange,
  };
  const { rerender } = render(<SelectRow {...props} value="en" icon={<svg aria-hidden />} />);
  const trigger = screen.getByRole("combobox", { name: "Language" });
  expect(screen.getByText("Language").classList.contains("truncate")).toBe(true);
  expect(trigger.classList.contains("shrink-0")).toBe(true);
  await user.tab();
  expect(document.activeElement).toBe(trigger);
  await user.keyboard("{Enter}");
  const french = await screen.findByRole("option", { name: "French" });
  await user.keyboard("{ArrowDown}");
  await vi.waitFor(() => expect(document.activeElement).toBe(french));
  await user.keyboard("{Enter}");
  expect(onChange).toHaveBeenCalledWith("fr");
  rerender(<SelectRow {...props} value="fr" />);
  expect(trigger.textContent).toBe("French");
});

test("a second line describes the trigger only when present", () => {
  const props = {
    name: "Language",
    options: [{ value: "en", label: "English" }],
    value: "en",
    onChange: vi.fn(),
  };
  const { rerender } = render(<SelectRow {...props} secondLine="System language: English" />);
  const trigger = screen.getByRole("combobox", {
    name: "Language",
    description: "System language: English",
  });
  expect(trigger.parentElement?.dataset.detail).toBe("true");
  rerender(<SelectRow {...props} />);
  expect(trigger.hasAttribute("aria-describedby")).toBe(false);
  expect(trigger.parentElement?.dataset.detail).toBe("false");
});
