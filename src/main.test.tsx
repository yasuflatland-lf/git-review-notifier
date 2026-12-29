import { act, screen } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import html from "../index.html?raw";

afterEach(() => {
  vi.unstubAllEnvs();
  vi.unstubAllGlobals();
  vi.resetModules();
  document.body.replaceChildren();
});

test("startup mounts the panel in index.html", async () => {
  vi.stubEnv("VITE_IPC", "mock");
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observe() {}
      disconnect() {}
    },
  );
  const page = new DOMParser().parseFromString(html, "text/html");
  document.body.replaceChildren(...page.body.childNodes);
  await act(() => import("@/main"));
  expect(screen.getByTestId("panel")).toBeTruthy();
});

test("startup fails when index.html has no root", async () => {
  await expect(import("@/main")).rejects.toThrow("index.html has no #root element");
});
