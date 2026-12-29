import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { ToggleRow } from "./ToggleRow";

test("the switch action precedes the row name and supplies the title", () => {
  const props = { name: "acme/api", value: false, onChange: vi.fn() };
  const { rerender } = render(<ToggleRow {...props} switchLabel="Turn notifications off" />);
  const control = screen.getByRole("switch", { name: "Turn notifications off acme/api" });
  expect(control.title).toBe("Turn notifications off");
  rerender(<ToggleRow {...props} />);
  screen.getByRole("switch", { name: "acme/api" });
});
test("the switch has a rich label and optional description", async () => {
  const user = userEvent.setup();
  const onChange = vi.fn();
  const { rerender } = render(
    <ToggleRow
      beforeName={<span>Handle</span>}
      afterSwitch={<span>Extra</span>}
      icon={<svg aria-hidden />}
      name={<strong>Repo</strong>}
      secondLine={<span>Open</span>}
      value={false}
      onChange={onChange}
    />,
  );
  const control = screen.getByRole("switch", { name: "Repo", description: "Open", checked: false });
  expect(control.parentElement?.firstElementChild).toBe(screen.getByText("Handle"));
  expect(control.nextElementSibling).toBe(screen.getByText("Extra"));
  expect(screen.getByText("Repo").parentElement?.classList.contains("truncate")).toBe(true);
  expect(screen.getByText("Open").parentElement?.classList.contains("wrap-anywhere")).toBe(true);
  expect(control.parentElement?.classList.contains("py-5")).toBe(true);
  await user.tab();
  expect(document.activeElement).toBe(control);
  await user.keyboard(" ");
  expect(onChange).toHaveBeenCalledWith(true);
  rerender(<ToggleRow name="Repo" value onChange={onChange} />);
  expect(screen.getByRole("switch", { checked: true }).hasAttribute("aria-describedby")).toBe(
    false,
  );
  await user.keyboard("{Enter}");
  expect(onChange).toHaveBeenLastCalledWith(false);
});
