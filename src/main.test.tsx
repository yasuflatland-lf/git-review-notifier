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
  return vi.mocked(createRoot).mock.results[0].value;
}

test("startup mounts the panel in index.html", async () => {
  const root = await mount();
  expect(screen.getByTestId("panel")).toBeTruthy();
  act(() => root.unmount());
});

test("the settings window opens the page named in the URL", async () => {
  const url = window.location.href;
  try {
    window.history.replaceState(null, "", "?window=settings&page=account");
    const root = await mount();
    expect(screen.getByRole("heading", { name: "Account" })).toBeTruthy();
    act(() => root.unmount());
  } finally {
    window.history.replaceState(null, "", url);
  }
});

test("startup fails when index.html has no root", async () => {
  await expect(import("@/main")).rejects.toThrow("index.html has no #root element");
});
