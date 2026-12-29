import { assert, expect, it } from "vitest";
import { createFixtures, opsSource, plaSource } from "./fixtures";
import { api, platform, web } from "./fixtures/trees";
import type { PanelStateDto } from "./generated/PanelStateDto";
import type { SettingsStateDto } from "./generated/SettingsStateDto";
import { MockClient } from "./mockClient";

const now = 1700000000000;
function observe() {
  const client = new MockClient(now);
  const panels: PanelStateDto[] = [];
  const settings: SettingsStateDto[] = [];
  const stopPanel = client.onPanelState((state) => panels.push(state));
  const stopSettings = client.onSettingsState((state) => settings.push(state));
  return { client, panels, settings, stopPanel, stopSettings };
}

it("reads fixture snapshots and records window requests without emitting changes", async () => {
  const { client, panels, settings } = observe();
  const panel = await client.panelState();
  expect(panel.tree.sections.map((s) => s.count)).toEqual([1, 5, 3, 1]);
  expect(panel.tree.sections[0].entries[0]).toMatchObject({
    row: { actorLines: [{ time: now - 300000 }, { time: now - 1080000 }] },
  });
  expect((await client.settingsState()).patterns.map((p) => p.source)).toEqual([
    plaSource,
    opsSource,
  ]);
  expect((await client.repositories("")).entries.map((r) => r.openPullRequests)).toEqual([
    4, 0, 4, 2,
  ]);
  expect((await client.repositories("api")).entries[0].name.ranges).toEqual([{ start: 5, end: 8 }]);
  expect((await client.repositories("other")).entries).toEqual([]);
  for (const source of [plaSource, opsSource]) {
    const preview = await client.previewPattern(source);
    for (const { slot, range } of preview.slots)
      expect(source.slice(range.start, range.end)).toBe(`{${slot}}`);
    expect(preview.outcome.kind).toBe("result");
  }
  expect((await client.previewPattern("other")).outcome).toEqual({
    kind: "result",
    groups: [],
    unmatched: 10,
  });
  await client.openTarget("https://github.com/");
  await client.resizePanel(377.5);
  await client.openSettings("bots");
  expect(client.openedUrls).toEqual(["https://github.com/"]);
  expect(client.height).toBe(377.5);
  expect(client.openedSettingsPages).toEqual(["bots"]);
  expect(panels).toEqual([]);
  expect(settings).toEqual([]);
});

it("switches views, preserves collapsed groups across search and clears activity on close", async () => {
  const { client, panels, settings } = observe();
  await client.setView("byRepository");
  expect(settings.shift()?.view).toBe("byRepository");
  const sections = panels.shift()?.tree.sections;
  expect(sections?.map((s) => [s.key, s.count, s.muted])).toEqual([
    [{ kind: "repository", repository: platform }, 4, false],
    [{ kind: "repository", repository: api }, 2, false],
    [{ kind: "repository", repository: web }, 0, true],
  ]);
  expect(sections?.[1].entries.at(-1)).toMatchObject({ row: { emphasis: "dimmed" } });
  const section = { kind: "repository", repository: platform } as const;
  await client.setCollapsed({ kind: "group", section, group: "PLA-482" }, true);
  expect(panels.shift()?.tree.sections[0].entries[1]).toMatchObject({ group: { collapsed: true } });
  await client.setSearchQuery("retry");
  const result = panels.shift();
  expect(result?.tree.matchCount).toBe(3);
  expect(result?.tree.sections[0].entries[0]).toMatchObject({
    group: {
      collapsed: false,
      rows: [
        { title: { ranges: [{ start: 5, end: 10 }] } },
        { title: { ranges: [{ start: 4, end: 9 }] } },
      ],
    },
  });
  await client.setSearchQuery("nothing");
  expect(panels.shift()?.tree).toEqual({ sections: [], matchCount: 0 });
  await client.panelClosed();
  const closed = panels.shift();
  expect(closed?.query).toBe("");
  expect(closed?.tree.sections[0].entries[1]).toMatchObject({ group: { collapsed: true } });
  expect(closed?.tree.sections[1].entries[0]).toMatchObject({ row: { newActivity: false } });
  await client.setView("forYou");
  expect(panels.shift()?.view).toBe("forYou");
  await client.setCollapsed(
    { kind: "section", section: { kind: "category", category: "review" } },
    true,
  );
  expect(panels.shift()?.tree.sections[1].collapsed).toBe(true);
  await client.refresh();
  expect(panels.shift()?.sync.lastSuccess).toBe(now);
});

it("publishes settings changes and updates the panel", async () => {
  const { client, panels, settings, stopPanel, stopSettings } = observe();
  await client.setRepositoryMuted(api, true);
  expect(settings.shift()?.mutedRepositories).toContainEqual(api);
  expect(panels.shift()?.tree.sections[0].entries[0]).toMatchObject({ row: { muted: true } });
  expect((await client.repositories("api")).entries[0].muted).toBe(true);
  await client.setRepositoryMuted(api, false);
  expect(settings.shift()?.mutedRepositories).not.toContainEqual(api);
  expect(panels.shift()?.tree.sections[0].entries[0]).toMatchObject({ row: { muted: false } });
  await client.setBotTrusted("codecov[bot]", true);
  expect(settings.shift()?.knownBots[0].trusted).toBe(true);
  expect(panels.shift()).toEqual(await client.panelState());
  await client.setLanguage({ kind: "explicit", locale: "ja" });
  expect(settings.shift()?.locale).toBe("ja");
  expect(panels.shift()?.locale).toBe("ja");
  await client.setLaunchAtLogin(false);
  expect(settings.shift()?.launchAtLogin).toBe(false);
  await client.setShortcut({ modifiers: ["meta"], key: "P" });
  expect(settings.shift()?.shortcut?.key).toBe("P");
  await client.setShortcut();
  expect(settings.shift()?.shortcut).toBeNull();
  await expect(client.setShortcut({ modifiers: ["control"], key: "K" })).rejects.toEqual({
    kind: "clash",
  });
  await client.savePatterns([]);
  expect(settings.shift()?.patterns).toEqual([]);
  expect(panels.shift()).toEqual(await client.panelState());
  stopPanel();
  stopSettings();
  await client.setLanguage({ kind: "matchSystem" });
  expect(panels).toEqual([]);
  expect(settings).toEqual([]);
  expect((await new MockClient(now).settingsState()).launchAtLogin).toBe(true);
});

it("uses the preview rejection when saving an invalid rule", async () => {
  const { client, panels, settings } = observe();
  const [rule] = (await client.settingsState()).patterns;
  for (const source of ["PLA-", "PLA-{id}{id}", "PLA-{id} {total}", "{id}", "PLA-{id} {x}"]) {
    const { outcome } = await client.previewPattern(source);
    expect(outcome.kind).toBe("rejected");
    await expect(client.savePatterns([rule, { ...rule, source }])).rejects.toEqual({
      ...outcome,
      index: 1,
    });
  }
  expect(settings).toEqual([]);
  expect(panels).toEqual([]);
});

it("keeps an empty panel empty across view and search changes", async () => {
  const { empty, firstSync } = createFixtures(now);
  const client = new MockClient(now, empty);
  await client.setView("byRepository");
  expect((await client.panelState()).tree).toEqual(empty.tree);
  await client.setSearchQuery("retry");
  expect((await client.panelState()).tree).toEqual({ sections: [], matchCount: 0 });
  await client.setSearchQuery("");
  expect((await client.panelState()).tree).toEqual(empty.tree);

  client.pushPanelState(firstSync);
  await client.setView("byRepository");
  expect((await client.panelState()).tree.sections).toEqual([]);
  await client.refresh();
  expect((await client.panelState()).tree.sections.length).toBeGreaterThan(0);
});

it("emits device login completion and a replacement code pushed by the screen test", async () => {
  const { client, panels } = observe();
  const { showingCode, done } = createFixtures(now);
  await client.startLogin("publicOnly");
  expect(panels.shift()).toEqual(showingCode);
  client.pushPanelState(done);
  expect(panels.shift()).toEqual(done);
  const { access } = showingCode;
  assert(access.kind === "login" && access.state.kind === "showingCode");
  access.state.userCode = "WXYZ-1234";
  access.state.expiresAt += 900000;
  client.pushPanelState(showingCode);
  expect(panels).toEqual([showingCode]);
  expect(await client.panelState()).toEqual(showingCode);
});

it("reports login steps and errors", async () => {
  const { client, panels, settings } = observe();
  await client.logOut();
  expect(panels.shift()?.account).toBeNull();
  await client.startLogin("publicOnly");
  expect(panels.shift()?.access).toMatchObject({
    kind: "login",
    state: { kind: "showingCode", expiresAt: now + 900000 },
  });
  await client.cancelLogin();
  expect(panels.shift()?.access).toEqual({ kind: "login", state: { kind: "idle" } });
  await expect(client.loginWithToken("missing-scope")).rejects.toMatchObject({
    kind: "failed",
    failure: { kind: "missingScope" },
  });
  expect(panels.shift()?.access).toMatchObject({ state: { kind: "failed" } });
  await client.loginWithToken("ok");
  expect(panels.shift()?.access).toMatchObject({ state: { kind: "done" } });
  expect(settings.shift()?.account.login).toBe("mika");
  await client.refresh();
  expect(panels.shift()?.access).toEqual({ kind: "loggedIn" });
});

it("can start on each login failure, sync failure, first sync and empty state", async () => {
  const fixtures = createFixtures(now);
  for (const state of [
    ...fixtures.failedLogins,
    ...fixtures.failedSyncs,
    fixtures.firstSync,
    fixtures.empty,
  ]) {
    expect(await new MockClient(now, state).panelState()).toEqual(state);
  }
});
