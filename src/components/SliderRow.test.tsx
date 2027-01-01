import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { SliderRow } from "./SliderRow";

beforeEach(() => {
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observe() {}
      unobserve() {}
      disconnect() {}
    },
  );
});

afterEach(() => {
  vi.unstubAllGlobals();
});

type Handlers = {
  onChange: (value: number) => void;
  onCommit: (value: number) => void;
};

function Row({ onChange, onCommit }: Handlers) {
  const [value, setValue] = useState(50);
  return (
    <SliderRow
      name={<span>Volume</span>}
      startLabel="Quiet"
      endLabel="Loud"
      value={value}
      onChange={(next) => {
        onChange(next);
        setValue(next);
      }}
      onCommit={onCommit}
    />
  );
}

function renderSlider() {
  const onChange = vi.fn();
  const onCommit = vi.fn();
  render(<Row onChange={onChange} onCommit={onCommit} />);
  const slider = screen.getByRole("slider", { name: "Volume" });
  return { slider, onChange, onCommit };
}

test("the row names the slider and exposes its value and limits", () => {
  const { slider } = renderSlider();
  expect(slider.getAttribute("aria-valuenow")).toBe("50");
  expect(slider.getAttribute("aria-valuemin")).toBe("0");
  expect(slider.getAttribute("aria-valuemax")).toBe("100");
  expect(screen.getByText("Quiet")).toBeTruthy();
  expect(screen.getByText("Loud")).toBeTruthy();
});

test("each key that moves the thumb changes and commits the value", async () => {
  const user = userEvent.setup();
  const { slider, onChange, onCommit } = renderSlider();
  await user.tab();
  expect(document.activeElement).toBe(slider);
  await user.keyboard("{ArrowRight}{Home}{End}");
  expect(onChange.mock.calls).toEqual([[51], [0], [100]]);
  expect(onCommit.mock.calls).toEqual([[51], [0], [100]]);
});

test("pressing and dragging change the value, and release commits it once", async () => {
  const user = userEvent.setup();
  const { slider, onChange, onCommit } = renderSlider();
  const target = slider.closest<HTMLElement>('[data-slot="slider"]');
  if (!target) throw new Error("Missing slider root");
  const captured = new Set<number>();
  target.setPointerCapture = (id) => captured.add(id);
  target.hasPointerCapture = (id) => captured.has(id);
  target.releasePointerCapture = (id) => captured.delete(id);
  target.getBoundingClientRect = () => new DOMRect(0, 0, 144, 21);

  await user.pointer({ target, keys: "[MouseLeft>]", coords: { clientX: 36 } });
  expect(onChange.mock.calls).toEqual([[25]]);
  expect(onCommit).not.toHaveBeenCalled();
  await user.pointer({ target, coords: { clientX: 108 } });
  expect(onChange.mock.calls).toEqual([[25], [75]]);
  expect(onCommit).not.toHaveBeenCalled();
  await user.pointer("[/MouseLeft]");
  expect(onCommit.mock.calls).toEqual([[75]]);
});
