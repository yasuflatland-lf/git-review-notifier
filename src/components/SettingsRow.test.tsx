import { render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
import { SettingsRow } from "./SettingsRow";

test("draws the parts in order and marks a second line", () => {
  const { rerender } = render(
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
  expect(row?.dataset.slot).toBe("settings-row");
  expect(row?.dataset.detail).toBe("true");
  expect(row?.dataset.variant).toBe("account");
  const name = screen.getByText("Name");
  expect(name.id).toBe("name");
  expect(screen.getByText("Detail").id).toBe("detail");
  expect(Array.from(row?.children ?? [])).toEqual([
    screen.getByText("Before"),
    screen.getByText("Icon"),
    name.parentElement,
    control,
  ]);

  rerender(
    <SettingsRow label="Name">
      <button type="button">Control</button>
    </SettingsRow>,
  );
  const simpleRow = screen.getByRole("button").parentElement;
  expect(simpleRow?.dataset.detail).toBe("false");
  expect(simpleRow?.dataset.variant).toBe("default");
});
