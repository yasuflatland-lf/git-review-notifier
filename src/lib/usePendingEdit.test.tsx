import { act, renderHook } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import { usePendingEdit } from "./usePendingEdit";

afterEach(() => {
  vi.restoreAllMocks();
});

test("commit shows the edit immediately and sends it to save", () => {
  const save = vi.fn(async (_next: number) => {});
  const { result } = renderHook(() => usePendingEdit<number>(1, Object.is, save));
  expect(result.current.shown).toBe(1);
  act(() => result.current.commit(0));
  expect(result.current.shown).toBe(0);
  expect(save).toHaveBeenCalledWith(0);
});

test("only a matching saved value releases the edit", () => {
  const { result, rerender } = renderHook(
    (saved) =>
      usePendingEdit(
        saved,
        (a, b) => a.level === b.level,
        async () => {},
      ),
    { initialProps: { level: 1 } },
  );
  const edit = { level: 3 };
  act(() => result.current.commit(edit));
  rerender({ level: 2 });
  expect(result.current.shown).toBe(edit);
  const confirmed = { level: 3 };
  rerender(confirmed);
  expect(result.current.shown).toBe(confirmed);
  rerender({ level: 4 });
  expect(result.current.shown.level).toBe(4);
});

test("new callbacks cannot confirm an edit equal to the starting value", () => {
  const { result, rerender } = renderHook(
    (saved) =>
      usePendingEdit(
        saved,
        (a, b) => a === b,
        async () => {},
      ),
    { initialProps: 1 },
  );
  act(() => result.current.commit(1));
  rerender(1);
  rerender(2);
  expect(result.current.shown).toBe(1);
});

test("a rejected save logs the error and restores the latest saved value", async () => {
  const log = vi.spyOn(console, "error").mockImplementation(() => {});
  const error = new Error("Save failed");
  const { result, rerender } = renderHook(
    (saved) => usePendingEdit(saved, Object.is, () => Promise.reject(error)),
    { initialProps: 1 },
  );
  act(() => result.current.commit(3));
  rerender(2);
  await act(async () => {});
  expect(log).toHaveBeenCalledWith(error);
  expect(result.current.shown).toBe(2);
});

const repeated = { level: 1 };
test.each([
  { first: 1, second: 2 },
  { first: 1, second: 1 },
  { first: repeated, second: repeated },
])("rejecting the save of $first keeps the next edit of $second", async ({ first, second }) => {
  const log = vi.spyOn(console, "error").mockImplementation(() => {});
  const error = new Error("First save failed");
  const save = vi.fn(async (_next: typeof first) => {}).mockRejectedValueOnce(error);
  const { result } = renderHook(() => usePendingEdit<typeof first>(0, Object.is, save));
  act(() => result.current.commit(first));
  await act(async () => result.current.commit(second));
  expect(log).toHaveBeenCalledWith(error);
  expect(result.current.shown).toBe(second);
});
