import { fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { createRef, useState } from "react";
import { expect, test, vi } from "vitest";
import { PatternField } from "./PatternField";

function Editor() {
  const [source, setSource] = useState("");
  return (
    <PatternField
      label="Selected pattern"
      source={source}
      slots={[]}
      errorKey={null}
      onChange={setSource}
    />
  );
}
test("the labelled field accepts keyboard edits without parsing", async () => {
  const user = userEvent.setup();
  render(<Editor />);
  await user.tab();
  const input = screen.getByRole<HTMLInputElement>("textbox", { name: "Selected pattern" });
  expect(document.activeElement).toBe(input);
  expect(input.getAttribute("spellcheck")).toBe("false");
  expect(input.getAttribute("autocomplete")).toBe("off");
  await user.keyboard("OPS-");
  expect(input.value).toBe("OPS-");
  expect(input.hasAttribute("aria-describedby")).toBe(false);
});
test("the mirror clamps stale UTF-16 ranges, follows scroll and links the error", () => {
  const ref = createRef<HTMLInputElement>();
  const source = "🚀 {id} {n";
  const { container } = render(
    <PatternField
      ref={ref}
      label="Selected pattern"
      source={source}
      slots={[
        { start: 3, end: 7 },
        { start: 8, end: 11 },
        { start: 12, end: 19 },
      ]}
      errorKey="pattern.missing_id"
      onChange={vi.fn()}
    />,
  );
  const input = screen.getByRole("textbox", { description: "The group key cannot be determined." });
  expect(ref.current).toBe(input);
  expect(input.getAttribute("aria-invalid")).toBe("true");
  const mirror = container.querySelector('[aria-hidden="true"]');
  expect(mirror?.lastChild?.nodeName).toBe("SPAN");
  expect(mirror?.lastChild?.textContent).toBe("");
  expect(mirror?.textContent).toBe(source);
  screen.getByText("{id}");
  expect(screen.getByText("{id}").parentElement).toBe(mirror);
  expect(screen.getByText("{n").parentElement).toBe(mirror);
  fireEvent.scroll(input, { target: { scrollLeft: 14 } });
  expect(mirror?.scrollLeft).toBe(14);
  input.scrollLeft = 7;
  fireEvent.select(input, { target: { selectionStart: 3, selectionEnd: 3 } });
  expect(mirror?.scrollLeft).toBe(7);
});
test("Enter confirms unless an input method is composing", () => {
  const onConfirm = vi.fn();
  render(
    <PatternField
      label="New pattern"
      source="PLA-{id}"
      slots={[]}
      errorKey={null}
      onChange={vi.fn()}
      onConfirm={onConfirm}
    />,
  );
  const input = screen.getByRole("textbox", { name: "New pattern" });
  fireEvent.keyDown(input, { key: "Enter", isComposing: true });
  fireEvent.keyDown(input, { key: "Enter", keyCode: 229 });
  fireEvent.keyDown(input, { key: "a" });
  expect(onConfirm).not.toHaveBeenCalled();
  fireEvent.keyDown(input, { key: "Enter" });
  expect(onConfirm).toHaveBeenCalledOnce();
});
test("a rejection reason can wrap in a narrow field", () => {
  const { container } = render(
    <PatternField
      label="Selected pattern"
      source="{n}"
      slots={[]}
      errorKey="pattern.missing_id"
      onChange={vi.fn()}
    />,
  );
  const reason = screen.getByText("The group key cannot be determined.");
  for (let node: Element | null = reason; node && node !== container; node = node.parentElement) {
    expect([...node.classList]).not.toContain("whitespace-nowrap");
  }
});
