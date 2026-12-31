import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { expect, test } from "vitest";
import { SegmentedControl } from "./SegmentedControl";

function View() {
  const [value, setValue] = useState(4);
  return (
    <SegmentedControl
      options={[
        { value: 4, label: "One" },
        { value: 8, label: "Two", trailing: <span>8</span> },
      ]}
      value={value}
      onChange={setValue}
    />
  );
}
test("arrows change the active tab and preserve typed values", async () => {
  const user = userEvent.setup();
  render(<View />);
  for (const tab of screen.getAllByRole("tab")) {
    expect(tab.hasAttribute("aria-controls")).toBe(false);
  }
  await user.tab();
  expect(document.activeElement).toBe(screen.getByRole("tab", { selected: true, name: "One" }));
  await user.keyboard("{ArrowRight}");
  expect(await screen.findByRole("tab", { selected: true, name: "Two 8" })).toBe(
    document.activeElement,
  );
  await user.keyboard("{ArrowLeft}");
  expect(await screen.findByRole("tab", { selected: true, name: "One" })).toBe(
    document.activeElement,
  );
});
