import { fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { createRef, useState } from "react";
import { expect, test, vi } from "vitest";
import { PatternField } from "./PatternField";

function Editor() {
  const [source, setSource] = useState("");
  return <PatternField source={source} slots={[]} errorKey={null} onChange={setSource} />;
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
      source={source}
      slots={[
        { slot: "id", range: { start: 3, end: 7 } },
        { slot: "n", range: { start: 8, end: 11 } },
        { slot: "total", range: { start: 12, end: 19 } },
      ]}
      errorKey="pattern.missing_id"
      onChange={vi.fn()}
    />,
  );
  const input = screen.getByRole("textbox", { description: "The group key cannot be determined." });
  expect(ref.current).toBe(input);
  expect(input.getAttribute("aria-invalid")).toBe("true");
  const mirror = container.querySelector('[aria-hidden="true"]');
  expect(mirror?.lastElementChild?.matches("span.inline-block.w-2")).toBe(true);
  expect(mirror?.textContent).toBe(source);
  expect(screen.getByText("{id}").classList.contains("bg-pattern-slot-bg")).toBe(true);
  expect(screen.getByText("{id}").parentElement).toBe(mirror);
  expect(screen.getByText("{n").parentElement).toBe(mirror);
  fireEvent.scroll(input, { target: { scrollLeft: 14 } });
  expect(mirror?.scrollLeft).toBe(14);
  input.scrollLeft = 7;
  fireEvent.select(input, { target: { selectionStart: 3, selectionEnd: 3 } });
  expect(mirror?.scrollLeft).toBe(7);
});
