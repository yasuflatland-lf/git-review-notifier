import type { IpcClient } from "./client";
import { createFixtures } from "./fixtures";
import { marked } from "./fixtures/trees";
import type { AccessScopeDto } from "./generated/AccessScopeDto";
import type { CollapseKeyDto } from "./generated/CollapseKeyDto";
import type { LanguagePreferenceDto } from "./generated/LanguagePreferenceDto";
import type { LoginErrorDto } from "./generated/LoginErrorDto";
import type { PanelStateDto } from "./generated/PanelStateDto";
import type { PatternErrorDto } from "./generated/PatternErrorDto";
import type { PatternPreviewDto } from "./generated/PatternPreviewDto";
import type { PatternRuleDto } from "./generated/PatternRuleDto";
import type { RepositoryNameDto } from "./generated/RepositoryNameDto";
import type { SectionKeyDto } from "./generated/SectionKeyDto";
import type { SettingsPageDto } from "./generated/SettingsPageDto";
import type { SettingsStateDto } from "./generated/SettingsStateDto";
import type { ShortcutDto } from "./generated/ShortcutDto";
import type { ShortcutErrorDto } from "./generated/ShortcutErrorDto";
import type { ViewDto } from "./generated/ViewDto";

function sameRepository(a: RepositoryNameDto, b: RepositoryNameDto) {
  return a.owner === b.owner && a.name === b.name;
}

function sameSection(a: SectionKeyDto, b: SectionKeyDto) {
  return a.kind === "category"
    ? b.kind === "category" && a.category === b.category
    : b.kind === "repository" && sameRepository(a.repository, b.repository);
}

// Search "retry" in the panel or "api" in repositories. See fixtures.previews for
// accepted and rejected sources. Control+K clashes and "missing-scope" fails login.
export class MockClient implements IpcClient {
  private readonly fixtures;
  private panel: PanelStateDto;
  private hasRows: boolean;
  private readonly collapseChoices: { key: CollapseKeyDto; collapsed: boolean }[] = [];
  private readonly settings: SettingsStateDto;
  private readonly panelListeners = new Set<(state: PanelStateDto) => void>();
  private readonly settingsListeners = new Set<(state: SettingsStateDto) => void>();
  readonly openedUrls: string[] = [];
  readonly openedSettingsPages: (SettingsPageDto | undefined)[] = [];
  height?: number;
  private requestedScope?: AccessScopeDto;

  constructor(
    private readonly now = Date.now(),
    initial?: PanelStateDto,
  ) {
    this.fixtures = createFixtures(now);
    this.panel = structuredClone(initial ?? this.fixtures.panel);
    this.hasRows = this.panel.tree.sections.length > 0 || this.panel.query !== "";
    this.settings = this.fixtures.settings;
    this.settings.view = this.panel.view;
  }

  onPanelState(listener: (state: PanelStateDto) => void) {
    this.panelListeners.add(listener);
    return () => {
      this.panelListeners.delete(listener);
    };
  }

  onSettingsState(listener: (state: SettingsStateDto) => void) {
    this.settingsListeners.add(listener);
    return () => {
      this.settingsListeners.delete(listener);
    };
  }

  private emitPanel() {
    for (const listener of this.panelListeners) listener(structuredClone(this.panel));
  }

  private emitSettings() {
    for (const listener of this.settingsListeners) listener(structuredClone(this.settings));
  }

  async panelState() {
    return structuredClone(this.panel);
  }

  pushPanelState(state: PanelStateDto) {
    this.panel = structuredClone(state);
    this.hasRows = state.tree.sections.length > 0 || state.query !== "";
    this.emitPanel();
  }

  async settingsState() {
    return structuredClone(this.settings);
  }

  private selectTree() {
    const { query, view } = this.panel;
    if (query === "" && this.hasRows) {
      this.panel.tree = structuredClone(this.fixtures.trees[view]);
      for (const { key, collapsed } of this.collapseChoices) this.applyCollapse(key, collapsed);
    } else if (query === "") {
      this.panel.tree = { sections: [], matchCount: null };
    } else if (query === "retry" && this.hasRows) {
      this.panel.tree = structuredClone(this.fixtures.retry[view]);
    } else {
      this.panel.tree = { sections: [], matchCount: 0 };
    }
  }

  async setView(view: ViewDto) {
    this.panel.view = this.settings.view = view;
    this.selectTree();
    this.emitPanel();
    this.emitSettings();
  }

  async setSearchQuery(query: string) {
    this.panel.query = query.split(/\s+/).filter(Boolean).join(" ").toLowerCase();
    this.selectTree();
    this.emitPanel();
  }

  async setCollapsed(key: CollapseKeyDto, collapsed: boolean) {
    if (this.panel.query !== "") {
      this.emitPanel();
      return;
    }
    const choice = this.collapseChoices.find(
      ({ key: saved }) =>
        sameSection(saved.section, key.section) &&
        (saved.kind === "section"
          ? key.kind === "section"
          : key.kind === "group" && saved.group === key.group),
    );
    if (choice) choice.collapsed = collapsed;
    else this.collapseChoices.push({ key: structuredClone(key), collapsed });
    this.applyCollapse(key, collapsed);
    this.emitPanel();
  }

  private applyCollapse(key: CollapseKeyDto, collapsed: boolean) {
    const section = this.panel.tree.sections.find((s) => sameSection(s.key, key.section));
    if (section) {
      if (key.kind === "section") section.collapsed = collapsed;
      else {
        for (const entry of section.entries) {
          if (entry.kind === "group" && entry.group.key === key.group)
            entry.group.collapsed = collapsed;
        }
      }
    }
  }

  async refresh() {
    const { access } = this.panel;
    if (
      this.panel.sync.phase === "firstSync" ||
      (access.kind === "login" && access.state.kind === "done")
    ) {
      this.panel.access = { kind: "loggedIn" };
    }
    if (this.panel.sync.phase === "firstSync") {
      this.hasRows = true;
      this.selectTree();
    }
    this.panel.sync = { phase: "idle", failure: null, lastSuccess: this.now };
    this.emitPanel();
  }

  async openTarget(url: string) {
    this.openedUrls.push(url);
  }

  async resizePanel(height: number) {
    this.height = height;
  }

  async openSettings(page?: SettingsPageDto) {
    this.openedSettingsPages.push(page);
  }

  private *sections() {
    const { trees, retry } = this.fixtures;
    for (const tree of new Set([
      this.panel.tree,
      ...Object.values(trees),
      ...Object.values(retry),
    ])) {
      yield* tree.sections;
    }
  }

  private *rows(kind?: SectionKeyDto["kind"]) {
    for (const section of this.sections()) {
      if (kind && section.key.kind !== kind) continue;
      for (const entry of section.entries) {
        if (entry.kind === "row") yield entry.row;
        else yield* entry.group.rows;
      }
    }
  }

  async panelClosed() {
    if (this.panel.query) {
      this.panel.query = "";
      this.selectTree();
    }
    for (const row of this.rows()) row.newActivity = false;
    this.emitPanel();
  }

  private showLogin(state: PanelStateDto) {
    if (this.panel.account !== null) {
      this.panel.access = structuredClone(state.access);
      this.emitPanel();
      return;
    }
    this.pushPanelState({ ...state, locale: this.settings.locale, view: this.settings.view });
  }

  async startLogin(scope: AccessScopeDto) {
    this.requestedScope = scope;
    this.showLogin(this.fixtures.showingCode);
  }

  async cancelLogin() {
    this.requestedScope = undefined;
    this.showLogin(this.panel.account === null ? this.fixtures.loggedOut : this.fixtures.panel);
  }

  async logOut() {
    this.requestedScope = undefined;
    this.pushPanelState({
      ...this.fixtures.loggedOut,
      locale: this.settings.locale,
      view: this.settings.view,
    });
  }

  async loginWithToken(token: string) {
    if (token === "missing-scope") {
      const failure = {
        kind: "missingScope",
        scope: this.requestedScope ?? this.settings.scope,
      } as const;
      this.showLogin({
        ...this.fixtures.loggedOut,
        access: { kind: "login", state: { kind: "failed", failure } },
      });
      throw { kind: "failed", failure } satisfies LoginErrorDto;
    }
    this.settings.scope = this.requestedScope ?? this.settings.scope;
    this.requestedScope = undefined;
    this.showLogin(this.fixtures.done);
    this.emitSettings();
  }

  async repositories(query: string) {
    const entries = this.fixtures.repositories;
    if (query === "") {
      return { entries: structuredClone(entries) };
    }
    if (query === "api") {
      return {
        entries: structuredClone([{ ...entries[0], name: marked("acme/api", 5, 8) }]),
      };
    }
    return { entries: [] };
  }

  async setRepositoryMuted(repository: RepositoryNameDto, muted: boolean) {
    const item = this.fixtures.repositories.find((item) =>
      sameRepository(item.repository, repository),
    );
    if (item) item.muted = muted;
    const list = this.settings.mutedRepositories;
    const index = list.findIndex((name) => sameRepository(name, repository));
    if (muted && index < 0) list.push(structuredClone(repository));
    if (!muted && index >= 0) list.splice(index, 1);
    for (const section of this.sections()) {
      if (section.key.kind === "repository" && sameRepository(section.key.repository, repository))
        section.muted = muted;
    }
    for (const row of this.rows("category")) {
      if (sameRepository(row.pullRequest.repository, repository)) row.muted = muted;
    }
    this.emitSettings();
    this.emitPanel();
  }

  async setBotTrusted(login: string, trusted: boolean) {
    const bot = this.settings.knownBots.find((bot) => bot.login === login);
    if (bot) bot.trusted = trusted;
    this.emitSettings();
    this.emitPanel();
  }

  async setLanguage(preference: LanguagePreferenceDto) {
    this.settings.language = structuredClone(preference);
    this.settings.locale = this.panel.locale =
      preference.kind === "matchSystem" ? "en" : preference.locale;
    this.emitSettings();
    this.emitPanel();
  }

  async setLaunchAtLogin(enabled: boolean) {
    this.settings.launchAtLogin = enabled;
    this.emitSettings();
  }

  async setShortcut(keys?: ShortcutDto) {
    if (keys?.key === "K" && keys.modifiers.join() === "control")
      throw { kind: "clash" } satisfies ShortcutErrorDto;
    this.settings.shortcut = structuredClone(keys ?? null);
    this.emitSettings();
  }

  async previewPattern(source: string): Promise<PatternPreviewDto> {
    return structuredClone(
      this.fixtures.previews.get(source) ?? {
        slots: [],
        outcome: { kind: "result", groups: [], unmatched: 10 },
      },
    );
  }

  async savePatterns(patterns: PatternRuleDto[]) {
    for (const [index, { source, enabled }] of patterns.entries()) {
      if (!enabled) continue;
      const outcome = this.fixtures.previews.get(source)?.outcome;
      if (outcome?.kind === "rejected")
        throw {
          kind: "rejected",
          index,
          error: structuredClone(outcome.error),
        } satisfies PatternErrorDto;
    }
    this.settings.patterns = structuredClone(patterns);
    this.emitSettings();
    this.emitPanel();
  }
}
