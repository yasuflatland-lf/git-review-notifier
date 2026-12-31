import { expect, it, vi } from "vitest";
import { createFixtures, plaSource } from "./fixtures";
import { api } from "./fixtures/trees";
import type { PanelStateDto } from "./generated/PanelStateDto";
import type { SettingsStateDto } from "./generated/SettingsStateDto";
import type { ShortcutDto } from "./generated/ShortcutDto";
import { MockClient } from "./mockClient";

const now = 1700000000000;

it("starts on every sample state", async () => {
  const { failedLogins, failedSyncs, firstSync, empty, withUpdate } = createFixtures(now);
  for (const state of [...failedLogins, ...failedSyncs, firstSync, empty, withUpdate]) {
    expect(await new MockClient(now, state).panelState()).toEqual(state);
  }
});

it("answers the scripted inputs", async () => {
  const client = new MockClient(now);
  const fixtures = createFixtures(now);
  await client.setSearchQuery("retry");
  expect((await client.panelState()).tree.matchCount).toBe(4);
  await client.setSearchQuery(" RETRY ");
  expect(await client.panelState()).toMatchObject({
    query: " RETRY ",
    tree: { toDo: [], watching: [], watchingHasNewActivity: false, matchCount: 0 },
  });

  const { entries } = await client.repositories("api");
  expect(entries).toHaveLength(1);
  expect(entries[0].name.ranges).toEqual([{ start: 5, end: 8 }]);
  expect(await client.previewPattern(plaSource)).toEqual(fixtures.previews.get(plaSource));
  expect(await client.previewPattern("unknown")).toEqual({
    slots: [],
    outcome: { kind: "result", groups: [], unmatched: 12 },
  });
  await expect(client.loginWithToken("missing-scope")).rejects.toEqual({
    kind: "failed",
    failure: { kind: "missingScope", scope: "privateIncluded" },
  });
  await expect(client.setShortcut({ modifiers: ["control"], key: "K" })).rejects.toEqual({
    kind: "clash",
  });
});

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

it("stores what a command sends and publishes it", async () => {
  const client = new MockClient(now);
  const { panel, settings, trees, empty, withUpdate, loggedOut } = createFixtures(now);
  const panels: PanelStateDto[] = [];
  const updates: SettingsStateDto[] = [];
  const stopPanel = client.onPanelState((state) => panels.push(state));
  const stopSettings = client.onSettingsState((state) => updates.push(state));

  expect((await client.panelState()).update).toBeNull();
  await client.setView("byRepository");
  settings.view = "byRepository";
  expect(updates.shift()).toEqual(settings);
  panel.view = "byRepository";
  panel.tree = structuredClone(trees.byRepository);
  expect(panels.shift()).toEqual(panel);

  const section = panel.tree.toDo[0];
  await client.setCollapsed({ kind: "section", section: section.key }, true);
  section.collapsed = true;
  expect(panels.shift()).toEqual(panel);

  settings.language = { kind: "explicit", locale: "ja" };
  await client.setLanguage(settings.language);
  settings.locale = panel.locale = "ja";
  expect(updates.shift()).toEqual(settings);
  expect(panels.shift()).toEqual(panel);

  await client.setLaunchAtLogin(false);
  settings.launchAtLogin = false;
  expect(updates.shift()).toEqual(settings);

  const bot = settings.knownBots[0];
  await client.setBotTrusted(bot.login, true);
  bot.trusted = true;
  expect(updates.shift()).toEqual(settings);

  await client.setRepositoryMuted(api, true);
  expect(updates.shift()).toEqual(settings);
  expect((await client.repositories("")).entries[0]).toMatchObject({
    repository: api,
    muted: true,
  });

  const shortcut: ShortcutDto = { modifiers: ["alt"], key: "J" };
  await client.setShortcut(shortcut);
  settings.shortcut = shortcut;
  expect(updates.shift()).toEqual(settings);

  settings.patterns = [{ kind: "fillInTemplate", source: "PLA-", enabled: true }];
  await client.savePatterns(settings.patterns);
  expect(updates.shift()).toEqual(settings);

  await client.refresh();
  panel.update = withUpdate.update;
  panel.tree = trees.byRepository;
  panel.sync = { phase: "idle", failure: null, lastSuccess: now };
  expect(panels.shift()).toEqual(panel);

  await client.logOut();
  expect(panels.shift()).toEqual({ ...loggedOut, locale: panel.locale, view: panel.view });

  client.pushPanelState(empty);
  expect(panels.shift()).toEqual(empty);

  stopPanel();
  stopSettings();
  await client.setLanguage({ kind: "matchSystem" });
  expect(panels).toEqual([]);
  expect(updates).toEqual([]);
});
