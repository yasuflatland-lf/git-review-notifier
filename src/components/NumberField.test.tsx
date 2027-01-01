import { fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { NumberField } from "./NumberField";

function renderField(min = 5) {
  const onCommit = vi.fn();
  const props = { value: 20, min, max: 120, onCommit, "aria-labelledby": "label" };
  const { rerender } = render(<NumberField {...props} />);
  const field = screen.getByRole<HTMLInputElement>("textbox");
  return { field, onCommit, props, rerender };
}

test("typing digits edits a numeric text field without committing", async () => {
  const user = userEvent.setup();
  const { field, onCommit } = renderField();
  expect(field.type).toBe("text");
  expect(field.inputMode).toBe("numeric");
  expect(field.value).toBe("20");
  await user.tab();
  await user.keyboard("{Backspace}{Backspace}３０");
  expect(field.value).toBe("30");
  expect(onCommit).not.toHaveBeenCalled();
});

test.each(["-5", "1.5", "words", "1234", "４０００"])("ignores a paste of %s", async (text) => {
  const user = userEvent.setup();
  const { field, onCommit } = renderField();
  await user.clear(field);
  await user.type(field, "42");
  field.select();
  await user.paste(text);
  expect(field.value).toBe("42");
  expect(onCommit).not.toHaveBeenCalled();
});

test.each(["{Enter}", "{Tab}"])(
  "%s commits either bound once and returns to value",
  async (key) => {
    const user = userEvent.setup();
    const { field, onCommit, props } = renderField();
    for (const bound of [props.min, props.max]) {
      await user.clear(field);
      await user.type(field, String(bound));
      await user.keyboard(key);
      expect(field.value).toBe("20");
      await user.tab();
    }
    expect(onCommit.mock.calls).toEqual([[5], [120]]);
  },
);

test.each(["{Enter}", "{Tab}"])("%s restores empty, invalid or unchanged numbers", async (key) => {
  const user = userEvent.setup();
  const { field, onCommit } = renderField();
  for (const text of ["", "4", "121", "020"]) {
    await user.clear(field);
    await user.keyboard(text + key);
    expect(field.value).toBe("20");
  }
  expect(onCommit).not.toHaveBeenCalled();
});

test.each(["{Enter}", "{Tab}"])("%s restores an empty field when zero is allowed", async (key) => {
  const user = userEvent.setup();
  const { field, onCommit } = renderField(0);
  await user.clear(field);
  await user.keyboard(key);
  expect(field.value).toBe("20");
  expect(onCommit).not.toHaveBeenCalled();
});

test("canceling composition lets a new value appear without committing", () => {
  const { field, onCommit, props, rerender } = renderField();
  fireEvent.compositionStart(field);
  fireEvent.compositionEnd(field);
  rerender(<NumberField {...props} value={30} />);
  expect(field.value).toBe("30");
  fireEvent.blur(field);
  expect(field.value).toBe("30");
  expect(onCommit).not.toHaveBeenCalled();
});

test.each([
  ["42", "42"],
  ["３０", "30"],
  ["abc", "42"],
  ["１２３４", "42"],
])("leaves %s alone until composition ends", (text, expected) => {
  const { field, onCommit } = renderField();
  fireEvent.change(field, { target: { value: "42" } });
  fireEvent.compositionStart(field);
  fireEvent.change(field, { target: { value: text } });
  fireEvent.keyDown(field, { key: "Enter" });
  expect(field.value).toBe(text);
  expect(onCommit).not.toHaveBeenCalled();
  fireEvent.compositionEnd(field);
  expect(field.value).toBe(expected);
  expect(onCommit).not.toHaveBeenCalled();
  fireEvent.keyDown(field, { key: "Enter" });
  expect(onCommit.mock.calls).toEqual([[Number(expected)]]);
});

test.each([{ isComposing: true }, { keyCode: 229 }])("ignores IME Enter with %o", (flags) => {
  const { field, onCommit } = renderField();
  fireEvent.change(field, { target: { value: "42" } });
  fireEvent.keyDown(field, { key: "Enter", ...flags });
  expect(field.value).toBe("42");
  expect(onCommit).not.toHaveBeenCalled();
});

test("a new value leaves the draft intact and appears after commit", () => {
  const { field, onCommit, props, rerender } = renderField();
  fireEvent.change(field, { target: { value: "42" } });
  rerender(<NumberField {...props} value={25} />);
  expect(field.value).toBe("42");
  fireEvent.blur(field);
  expect(onCommit.mock.calls).toEqual([[42]]);
  expect(field.value).toBe("25");
});

test("disabling discards the draft even after the field is enabled again", () => {
  const { field, onCommit, props, rerender } = renderField();
  fireEvent.change(field, { target: { value: "42" } });
  rerender(<NumberField {...props} disabled />);
  expect(field.value).toBe("20");
  rerender(<NumberField {...props} />);
  expect(field.value).toBe("20");
  expect(onCommit).not.toHaveBeenCalled();
});
