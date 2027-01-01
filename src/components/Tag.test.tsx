import { render, screen } from "@testing-library/react";
import { Check } from "lucide-react";
import { expect, test } from "vitest";
import { Tag } from "./Tag";

test("a tag frames its children and keeps the supplied ID and class", () => {
  render(
    <Tag id="fact" className="ms-3">
      <Check aria-hidden />
      Label
    </Tag>,
  );
  const tag = screen.getByText("Label");
  expect(tag.querySelector("svg")).not.toBeNull();
  expect(tag.id).toBe("fact");
  expect(tag.dataset.slot).toBe("tag");
  expect([...tag.classList]).toEqual(expect.arrayContaining(["ms-3", "text-11", "text-tag-text"]));
  expect(tag.className).not.toMatch(/tabular-nums|text-row-secondary-text|truncate|bg-/);
});

test("an icon alone gets narrower padding", () => {
  const { rerender } = render(<Tag id="icon">Label</Tag>);
  const tag = document.getElementById("icon");
  expect(tag?.classList.contains("px-8")).toBe(true);
  rerender(
    <Tag id="icon" iconOnly>
      <Check aria-hidden />
    </Tag>,
  );
  expect(tag?.classList.contains("px-5")).toBe(true);
  expect(tag?.classList.contains("px-8")).toBe(false);
});

test("only a shrinkable tag can give up its content width", () => {
  const { rerender } = render(<Tag>Label</Tag>);
  const tag = screen.getByText("Label");
  expect(tag.classList.contains("shrink-0")).toBe(true);
  rerender(<Tag shrink>Label</Tag>);
  expect(tag.classList.contains("shrink-0")).toBe(false);
  expect(tag.classList.contains("min-w-0")).toBe(true);
});
