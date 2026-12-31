import { act, renderHook } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { hasKind, useCommandFailure } from "./commandFailure";

function useFailure() {
  return useCommandFailure((reason) => (reason === "expected" ? reason : undefined));
}

test("an accepted rejection sets the failure until cleared", async () => {
  const { result } = renderHook(useFailure);
  await act(async () => result.current.run(Promise.reject("expected")));
  expect(result.current.failure).toBe("expected");
  act(result.current.clear);
  expect(result.current.failure).toBeUndefined();
});

test("an unaccepted rejection is logged and sets no failure", async ({ onTestFinished }) => {
  const report = vi.spyOn(console, "error").mockImplementation(() => {});
  onTestFinished(() => report.mockRestore());
  const { result } = renderHook(useFailure);
  await act(async () => result.current.run(Promise.reject("unexpected")));
  expect(report).toHaveBeenCalledWith("unexpected");
  expect(result.current.failure).toBeUndefined();
});

test.each(["run", "clear"] as const)(
  "a late rejection after another %s is ignored",
  async (action) => {
    const { result } = renderHook(useFailure);
    await act(async () => {
      result.current.run(Promise.reject("expected"));
      if (action === "run") result.current.run(Promise.resolve());
      else result.current.clear();
    });
    expect(result.current.failure).toBeUndefined();
  },
);

test("stable callbacks use the acceptance rule in effect at rejection", async () => {
  const { result, rerender } = renderHook((value) => useCommandFailure(() => value), {
    initialProps: "first",
  });
  const { run, clear } = result.current;
  let reject!: () => void;
  const command = new Promise((_, fail) => {
    reject = fail;
  });
  act(() => run(command));
  rerender("second");
  expect(result.current.run).toBe(run);
  expect(result.current.clear).toBe(clear);
  await act(async () => reject());
  expect(result.current.failure).toBe("second");
});

test.each([null, "expected", {}, { kind: "other" }])("hasKind rejects %j", (reason) => {
  expect(hasKind(reason, "expected")).toBe(false);
});
