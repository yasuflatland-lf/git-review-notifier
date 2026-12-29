import { act, screen } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import html from "../index.html?raw";

const originalUrl = location.href;

afterEach(() => {
  history.replaceState(null, "", originalUrl);
  vi.unstubAllEnvs();
  vi.resetModules();
  document.body.replaceChildren();
});

test("startup mounts the panel in index.html", async () => {
  const page = new DOMParser().parseFromString(html, "text/html");
  document.body.replaceChildren(...page.body.childNodes);
  await act(() => import("@/main"));
  expect(screen.getByTestId("panel")).toBeTruthy();
});

test.each([
  ["?window=settings", "Grouping"],
  ["?window=settings&page=general", "General"],
  ["?window=settings&page=unknown", "Grouping"],
])("startup opens %s on %s", async (query, name) => {
  vi.stubEnv("VITE_IPC", "mock");
  history.replaceState(null, "", query);
  const page = new DOMParser().parseFromString(html, "text/html");
  document.body.replaceChildren(...page.body.childNodes);
  await act(() => import("@/main"));
  await screen.findByRole("heading", { name });
});

test("startup fails when index.html has no root", async () => {
  await expect(import("@/main")).rejects.toThrow("index.html has no #root element");
});
