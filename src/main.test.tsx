import { act, screen } from "@testing-library/react";
import { createRoot } from "react-dom/client";
import { afterEach, expect, test, vi } from "vitest";
import html from "../index.html?raw";

vi.mock("react-dom/client", { spy: true });

afterEach(() => {
  vi.clearAllMocks();
  vi.unstubAllGlobals();
  vi.unstubAllEnvs();
  vi.resetModules();
  document.body.replaceChildren();
});

test("startup mounts the panel in index.html", async () => {
  vi.stubEnv("VITE_IPC", "mock");
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observe() {}
      unobserve() {}
      disconnect() {}
    },
  );
  const page = new DOMParser().parseFromString(html, "text/html");
  document.body.replaceChildren(...page.body.childNodes);
  await act(() => import("@/main"));
  expect(screen.getByTestId("panel")).toBeTruthy();
  const root = vi.mocked(createRoot).mock.results[0].value;
  act(() => root.unmount());
});

test("startup fails when index.html has no root", async () => {
  await expect(import("@/main")).rejects.toThrow("index.html has no #root element");
});
