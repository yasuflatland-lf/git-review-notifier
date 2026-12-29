import { act, screen } from "@testing-library/react";
import { createRoot } from "react-dom/client";
import { afterEach, expect, test, vi } from "vitest";
import html from "../index.html?raw";

vi.mock("react-dom/client", { spy: true });

const originalUrl = location.href;

afterEach(() => {
  for (const { value: root } of vi.mocked(createRoot).mock.results) {
    act(() => root.unmount());
  }
  history.replaceState(null, "", originalUrl);
  vi.clearAllMocks();
  vi.unstubAllGlobals();
  vi.unstubAllEnvs();
  vi.resetModules();
  document.body.replaceChildren();
});

async function mount() {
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
}

test("startup mounts the panel in index.html", async () => {
  await mount();
  expect(screen.getByTestId("panel")).toBeTruthy();
});

test.each([
  ["?window=settings&page=account", "Account"],
  ["?window=settings", "Grouping"],
  ["?window=settings&page=general", "General"],
  ["?window=settings&page=unknown", "Grouping"],
])("startup opens %s on %s", async (query, name) => {
  history.replaceState(null, "", query);
  await mount();
  await screen.findByRole("heading", { name });
});

test("startup fails when index.html has no root", async () => {
  await expect(import("@/main")).rejects.toThrow("index.html has no #root element");
});
