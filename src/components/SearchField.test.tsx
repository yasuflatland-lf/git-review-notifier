import { act, fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { createRef, type Ref, useState } from "react";
import { expect, test, vi } from "vitest";
import { SearchField, type SearchFieldHandle } from "./SearchField";

function Field({ ref, report }: { ref?: Ref<SearchFieldHandle>; report?: (text: string) => void }) {
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  return (
    <SearchField
      ref={ref}
      open={open}
      query={query}
      matchCount={1}
      placeholderKey="panel.search.placeholder"
      onOpenChange={setOpen}
      onQueryChange={(text) => {
        report?.(text);
        setQuery(text);
      }}
    />
  );
}

function expectCaret(text: string) {
  const input = screen.getByRole<HTMLInputElement>("textbox");
  expect(document.activeElement).toBe(input);
  expect(input.value).toBe(text);
  expect(input.selectionStart).toBe(text.length);
  expect(input.selectionEnd).toBe(text.length);
}

test("opens from the keyboard, consumes Escape and returns focus after either close action", async () => {
  const user = userEvent.setup();
  render(<Field />);
  const bubble = vi.fn();

  expect(screen.queryByRole("textbox")).toBeNull();
  await user.tab();
  const button = screen.getByRole("button", { name: "Search" });
  expect(document.activeElement).toBe(button);
  expect(button.dataset.size).toBe("icon-lg");
  expect(button.querySelector("svg")?.getAttribute("stroke-width")).toBe("1.25");
  await user.keyboard("{Enter}");
  expectCaret("");
  await user.keyboard(" ");
  expect(screen.queryByText("1 match")).toBeNull();
  await user.keyboard("abc");
  screen.getByText("1 match");
  document.body.addEventListener("keydown", bubble);
  expect(fireEvent.keyDown(screen.getByRole("textbox"), { key: "Escape" })).toBe(false);
  document.body.removeEventListener("keydown", bubble);
  expect(bubble).not.toHaveBeenCalled();
  expect(document.activeElement).toBe(screen.getByRole("button", { name: "Search" }));
  await user.click(screen.getByRole("button"));
  expectCaret("");
  await user.keyboard("x");
  await user.tab();
  expect(document.activeElement).toBe(screen.getByRole("button", { name: "Close search" }));
  await user.keyboard(" ");
  expect(document.activeElement).toBe(screen.getByRole("button", { name: "Search" }));
  await user.keyboard("{Enter}");
  expectCaret("");
});

test("openWith focuses at the end on open, replacement and identical text", async () => {
  const ref = createRef<SearchFieldHandle>();
  const user = userEvent.setup();
  render(<Field ref={ref} />);
  for (const text of ["x", "two", "two"]) {
    act(() => ref.current?.openWith(text));
    expectCaret(text);
    await user.keyboard("{Home}");
    await user.tab();
  }
});

test("parent opening uses the repository placeholder and shows zero but hides null", () => {
  const props = {
    query: "repo",
    placeholderKey: "settings.muted.search.placeholder" as const,
    onOpenChange: vi.fn(),
    onQueryChange: vi.fn(),
  };
  const { rerender } = render(<SearchField {...props} open={false} matchCount={null} />);
  rerender(<SearchField {...props} open matchCount={0} />);
  const input = screen.getByPlaceholderText("Search repositories");
  expect(input.getAttribute("spellcheck")).toBe("false");
  expect(input.getAttribute("autocomplete")).toBe("off");
  expectCaret("repo");
  screen.getByText("0 matches");
  rerender(<SearchField {...props} open matchCount={null} />);
  expect(screen.queryByText("0 matches")).toBeNull();
});

test("composition stays local through Escape and Enter, then sends the final text once", () => {
  const report = vi.fn();
  const bubble = vi.fn();
  render(<Field report={report} />);
  document.body.addEventListener("keydown", bubble);
  fireEvent.click(screen.getByRole("button"));
  const input = screen.getByRole<HTMLInputElement>("textbox");
  for (const key of ["Escape", "Enter"]) {
    fireEvent.keyDown(input, { key, isComposing: true });
    fireEvent.keyDown(input, { key, keyCode: 229 });
  }
  fireEvent.compositionStart(input);
  fireEvent.change(input, { target: { value: "a" } });
  fireEvent.keyDown(input, { key: "Escape" });
  fireEvent.keyDown(input, { key: "Enter" });
  expect(bubble).not.toHaveBeenCalled();
  expect(input.value).toBe("a");
  expect(report).not.toHaveBeenCalled();
  fireEvent.change(input, { target: { value: "accent" } });
  fireEvent.compositionEnd(input);
  fireEvent.keyDown(input, { key: "Enter" });
  document.body.removeEventListener("keydown", bubble);
  expect(bubble).toHaveBeenCalledOnce();
  fireEvent.input(input, { target: { value: "accent" } });
  expect(report).toHaveBeenCalledExactlyOnceWith("accent");
  fireEvent.compositionStart(input);
  fireEvent.change(input, { target: { value: "draft" } });
  fireEvent.click(screen.getByRole("button", { name: "Close search" }));
  fireEvent.click(screen.getByRole("button", { name: "Search" }));
  expectCaret("");
});

test("a parent close discards an input method draft without stealing focus", () => {
  const props = {
    placeholderKey: "panel.search.placeholder" as const,
    matchCount: null,
    query: "saved",
    onOpenChange: vi.fn(),
    onQueryChange: vi.fn(),
  };
  const { rerender } = render(<SearchField {...props} open />);
  const input = screen.getByRole<HTMLInputElement>("textbox");
  fireEvent.input(input, { target: { value: "draft" }, isComposing: true });
  expect(input.value).toBe("draft");
  expect(props.onQueryChange).not.toHaveBeenCalled();
  rerender(<SearchField {...props} open={false} />);
  expect(document.activeElement).not.toBe(screen.getByRole("button"));
  rerender(<SearchField {...props} open />);
  expectCaret("saved");
});
