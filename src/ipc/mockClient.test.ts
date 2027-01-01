import { expect, it, vi } from "vitest";
import { createFixtures } from "./fixtures";
import { MockClient } from "./mockClient";

const now = 1700000000000;

it("regroups the panel when another mock window changes the view", async ({ onTestFinished }) => {
  const key = "pr-nudger.mock.view";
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
    expect.objectContaining({ tree: createFixtures(now).retry.byRepository }),
  );
  expect((await panel.settingsState()).view).toBe("byRepository");
  stop();
  expect((await new MockClient(now).settingsState()).view).toBe("byRepository");
});

it("shares the mock language across windows and reloads", async ({ onTestFinished }) => {
  const key = "pr-nudger.mock.language";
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

it("shares dark appearance across mock windows and reloads", async ({ onTestFinished }) => {
  const key = "pr-nudger.mock.dark-appearance";
  vi.stubEnv("VITE_IPC", "mock");
  onTestFinished(() => {
    vi.unstubAllEnvs();
    localStorage.removeItem(key);
  });
  const panel = new MockClient(now);
  const settings = new MockClient(now);
  const changed = vi.fn();
  const updated = vi.fn();
  onTestFinished(panel.onPanelState(changed));
  onTestFinished(panel.onSettingsState(updated));
  expect((await panel.panelState()).darkAppearance).toEqual({ background: 50, text: 50 });
  const darkAppearance = { background: 10, text: 90 };
  await settings.setDarkAppearance(darkAppearance);
  expect((await settings.panelState()).darkAppearance).toEqual(darkAppearance);
  expect(await settings.settingsState()).toMatchObject({
    darkAppearance,
    defaultDarkAppearance: { background: 50, text: 50 },
  });
  window.dispatchEvent(new StorageEvent("storage", { key, newValue: localStorage.getItem(key) }));
  expect(changed).toHaveBeenCalledWith(expect.objectContaining({ darkAppearance }));
  expect(updated).toHaveBeenCalledWith(expect.objectContaining({ darkAppearance }));
  const reloaded = new MockClient(now);
  expect((await reloaded.panelState()).darkAppearance).toEqual(darkAppearance);
  await panel.logOut();
  expect((await panel.panelState()).darkAppearance).toEqual({ background: 50, text: 50 });
  await panel.loginWithToken("test");
  expect((await panel.panelState()).darkAppearance).toEqual(darkAppearance);
  expect((await reloaded.settingsState()).darkAppearance).toEqual(darkAppearance);
});

it("shares fading across mock windows and reloads", async ({ onTestFinished }) => {
  const key = "pr-nudger.mock.fading";
  vi.stubEnv("VITE_IPC", "mock");
  onTestFinished(() => {
    vi.unstubAllEnvs();
    localStorage.removeItem(key);
  });
  const panel = new MockClient(now);
  const settings = new MockClient(now);
  const updated = vi.fn();
  onTestFinished(panel.onSettingsState(updated));
  expect(await settings.settingsState()).toMatchObject({
    fading: { on: true, days: 30 },
    fadeDaysRange: { min: 1, max: 365 },
  });
  const fading = { on: false, days: 45 };
  await settings.setFading(fading);
  expect((await settings.settingsState()).fading).toEqual(fading);
  window.dispatchEvent(new StorageEvent("storage", { key, newValue: localStorage.getItem(key) }));
  expect(updated).toHaveBeenCalledWith(expect.objectContaining({ fading }));
  expect((await panel.settingsState()).fading).toEqual(fading);
  expect((await new MockClient(now).settingsState()).fading).toEqual(fading);
});
