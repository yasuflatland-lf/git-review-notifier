import { render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
import { SettingsRow } from "./SettingsRow";

test("draws the parts in order and gives the name and second line their ids", () => {
  render(
    <SettingsRow
      before={<span>Before</span>}
      icon="Icon"
      label="Name"
      labelId="name"
      description="Detail"
      descriptionId="detail"
      variant="account"
    >
      <button type="button">Control</button>
    </SettingsRow>,
  );
  const control = screen.getByRole("button");
  const row = control.parentElement;
  const name = screen.getByText("Name");
  expect(name.id).toBe("name");
  expect(screen.getByText("Detail").id).toBe("detail");
  expect(Array.from(row?.children ?? [])).toEqual([
    screen.getByText("Before"),
    screen.getByText("Icon"),
    name.parentElement,
    control,
  ]);
});

test("a field row aligns to the top, so a reason under the field does not move it", () => {
  render(
    <SettingsRow label="Name" variant="field">
      <input />
    </SettingsRow>,
  );
  const classes = screen.getByRole("textbox").parentElement?.classList;
  expect(classes).toContain("data-[variant=field]:items-start");
});
