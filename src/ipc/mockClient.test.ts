import { expect, it, vi } from "vitest";
import { createFixtures } from "./fixtures";
import { MockClient } from "./mockClient";

const now = 1700000000000;

it("regroups the panel when another mock window changes the view", async ({ onTestFinished }) => {
  const key = "grn.mock.view";
  vi.stubEnv("VITE_IPC", "mock");
  onTestFinished(() => {
    vi.unstubAllEnvs();
    localStorage.removeItem(key);
  });
  const panel = new MockClient(now);
  const settings = new MockClient(now);
  await panel.setSearchQuery("retry");
  const changed = vi.fn();
  const stop = panel.onPanelState(changed);
  await settings.setView("byRepository");
  expect(localStorage.getItem(key)).toBe("byRepository");
  window.dispatchEvent(new StorageEvent("storage", { key, newValue: "byRepository" }));
  expect(changed).toHaveBeenCalledWith(
    expect.objectContaining({ view: "byRepository", tree: createFixtures(now).retry.byRepository }),
  );
  expect((await panel.settingsState()).view).toBe("byRepository");
  stop();
  expect((await new MockClient(now).panelState()).view).toBe("byRepository");
});

it("shares the mock language across windows and reloads", async ({ onTestFinished }) => {
  const key = "grn.mock.language";
  vi.stubEnv("VITE_IPC", "mock");
  onTestFinished(() => {
    vi.unstubAllEnvs();
    localStorage.removeItem(key);
  });
  const panel = new MockClient(now);
  const settings = new MockClient(now);
  const changed = vi.fn();
  onTestFinished(panel.onPanelState(changed));
  await settings.setLanguage({ kind: "explicit", locale: "ja" });
  expect((await new MockClient(now).panelState()).locale).toBe("ja");
  window.dispatchEvent(new StorageEvent("storage", { key, newValue: localStorage.getItem(key) }));
  expect(changed).toHaveBeenCalledWith(expect.objectContaining({ locale: "ja" }));

  await settings.setLanguage({ kind: "matchSystem" });
  window.dispatchEvent(new StorageEvent("storage", { key, newValue: localStorage.getItem(key) }));
  expect((await panel.panelState()).locale).toBe(createFixtures(now).settings.locale);
  expect((await new MockClient(now).settingsState()).language).toEqual({ kind: "matchSystem" });
});
