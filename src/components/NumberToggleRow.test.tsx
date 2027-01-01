import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { NumberToggleRow } from "./NumberToggleRow";

function renderRow(on = true, secondLine: string | null = "Time between checks") {
  const onCommit = vi.fn();
  const onToggle = vi.fn();
  render(
    <NumberToggleRow
      name={<span>Interval</span>}
      unit="minutes"
      secondLine={secondLine}
      value={10}
      min={1}
      max={60}
      onCommit={onCommit}
      on={on}
      onToggle={onToggle}
    />,
  );
  const field = screen.getByRole<HTMLInputElement>("textbox", { name: "Interval minutes" });
  const toggle = screen.getByRole("switch", { name: "Interval" });
  return { field, toggle, onCommit, onToggle };
}

test("the field, unit and switch appear in order and both controls share the description", () => {
  const { field, toggle } = renderRow();
  const unit = screen.getByText("minutes");
  expect(field.nextElementSibling).toBe(unit);
  expect(unit.nextElementSibling).toBe(toggle);
  expect(screen.getByRole("textbox", { description: "Time between checks" })).toBe(field);
  expect(screen.getByRole("switch", { description: "Time between checks" })).toBe(toggle);
});

test("the field keeps its number while the switch is off", () => {
  const { field, toggle } = renderRow(false);
  expect(toggle.getAttribute("aria-checked")).toBe("false");
  expect(field.disabled).toBe(true);
  expect(field.value).toBe("10");
  expect(screen.getByRole("textbox", { description: "Time between checks" })).toBe(field);
  expect(screen.getByRole("switch", { description: "Time between checks" })).toBe(toggle);
});

test("neither control has aria-describedby without a second line", () => {
  const { field, toggle } = renderRow(true, null);
  expect(field.hasAttribute("aria-describedby")).toBe(false);
  expect(toggle.hasAttribute("aria-describedby")).toBe(false);
});

test("clicking the switch commits the typed number before toggling", async () => {
  const user = userEvent.setup();
  const { field, toggle, onCommit, onToggle } = renderRow();
  await user.clear(field);
  await user.type(field, "25");
  await user.click(toggle);
  expect(onCommit.mock.calls).toEqual([[25]]);
  expect(onToggle.mock.calls).toEqual([[false]]);
  expect(onCommit).toHaveBeenCalledBefore(onToggle);
});
