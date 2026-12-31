import { catalogs } from "../i18n/messages";
import type { IpcClient } from "./client";
import { createFixtures } from "./fixtures";
import { marked } from "./fixtures/trees";
import type { AccessScopeDto } from "./generated/AccessScopeDto";
import type { CollapseKeyDto } from "./generated/CollapseKeyDto";
import type { KeyPressDto } from "./generated/KeyPressDto";
import type { LanguagePreferenceDto } from "./generated/LanguagePreferenceDto";
import type { LoginErrorDto } from "./generated/LoginErrorDto";
import type { PanelStateDto } from "./generated/PanelStateDto";
import type { PatternPreviewDto } from "./generated/PatternPreviewDto";
import type { PatternRuleDto } from "./generated/PatternRuleDto";
import type { RepositoryNameDto } from "./generated/RepositoryNameDto";
import type { SectionKeyDto } from "./generated/SectionKeyDto";
import type { SettingsStateDto } from "./generated/SettingsStateDto";
import type { ShortcutErrorDto } from "./generated/ShortcutErrorDto";
import type { ViewDto } from "./generated/ViewDto";

const viewKey = "grn.mock.view";
const languageKey = "grn.mock.language";

function sameRepository(a: RepositoryNameDto, b: RepositoryNameDto) {
  return a.owner === b.owner && a.name === b.name;
}

function sameSection(a: SectionKeyDto, b: SectionKeyDto) {
  return a.kind === "category"
    ? b.kind === "category" && a.category === b.category
    : b.kind === "repository" && sameRepository(a.repository, b.repository);
}

function sampleTree(fixtures: ReturnType<typeof createFixtures>, view: ViewDto, query: string) {
  if (query === "") return structuredClone(fixtures.trees[view]);
  if (query === "retry") return structuredClone(fixtures.retry[view]);
  return { toDo: [], watching: [], watchingHasNewActivity: false, matchCount: 0 };
}

function missingScope(failedLogins: PanelStateDto[]) {
  for (const { access } of failedLogins) {
    if (
      access.kind === "login" &&
      access.state.kind === "failed" &&
      access.state.failure.kind === "missingScope"
    ) {
      return { access, failure: access.state.failure };
    }
  }
  throw new Error("Missing login fixture for missingScope");
}

// Search "retry" in the panel or "api" in repositories. Pattern sources are in
// fixtures.previews. The token "missing-scope" fails login and Control+K clashes.
// Refresh shows the update banner above the list.
export class MockClient implements IpcClient {
  private readonly mockWindow = import.meta.env.VITE_IPC === "mock" ? window : undefined;
  private readonly fixtures;
  private panel: PanelStateDto;
  private readonly settings: SettingsStateDto;
  private readonly panelListeners = new Set<(state: PanelStateDto) => void>();
  private readonly settingsListeners = new Set<(state: SettingsStateDto) => void>();

  constructor(
    private readonly now = Date.now(),
    initial?: PanelStateDto,
  ) {
    this.fixtures = createFixtures(now);
    this.panel = structuredClone(initial ?? this.fixtures.panel);
    this.settings = structuredClone(this.fixtures.settings);
    if (!initial) {
      const view = this.mockWindow?.localStorage.getItem(viewKey);
      if (view === "forYou" || view === "byRepository") this.applyView(view);
      if (this.mockWindow) this.restoreLanguage(this.mockWindow.localStorage.getItem(languageKey));
    }
  }

  onPanelState(listener: (state: PanelStateDto) => void) {
    this.panelListeners.add(listener);
    this.mockWindow?.addEventListener("storage", this.onStorage);
    return () => {
      this.panelListeners.delete(listener);
      this.stopStorageIfIdle();
    };
  }

  onSettingsState(listener: (state: SettingsStateDto) => void) {
    this.settingsListeners.add(listener);
    this.mockWindow?.addEventListener("storage", this.onStorage);
    return () => {
      this.settingsListeners.delete(listener);
      this.stopStorageIfIdle();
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
    this.emitPanel();
  }

  async settingsState() {
    return structuredClone(this.settings);
  }

  async setView(view: ViewDto) {
    this.mockWindow?.localStorage.setItem(viewKey, view);
    this.applyView(view);
  }

  private readonly onStorage = ({ key, newValue }: StorageEvent) => {
    if (key === languageKey) this.restoreLanguage(newValue);
    if (key === viewKey && (newValue === "forYou" || newValue === "byRepository")) {
      this.applyView(newValue);
    }
  };

  private stopStorageIfIdle() {
    if (!this.panelListeners.size && !this.settingsListeners.size) {
      this.mockWindow?.removeEventListener("storage", this.onStorage);
    }
  }

  private applyView(view: ViewDto) {
    this.settings.view = view;
    this.panel.tree = sampleTree(this.fixtures, this.settings.view, this.panel.query);
    this.emitPanel();
    this.emitSettings();
  }

  async setSearchQuery(query: string) {
    this.panel.query = query;
    this.panel.tree = sampleTree(this.fixtures, this.settings.view, query);
    this.emitPanel();
  }

  async setCollapsed(key: CollapseKeyDto, collapsed: boolean) {
    const { toDo, watching, matchCount } = this.panel.tree;
    if (matchCount !== null) return;
    for (const section of [...toDo, ...watching]) {
      if (!sameSection(section.key, key.section)) continue;
      if (key.kind === "section") section.collapsed = collapsed;
      else {
        for (const entry of section.entries) {
          if (entry.kind === "group" && entry.group.key === key.group)
            entry.group.collapsed = collapsed;
        }
      }
    }
    this.emitPanel();
  }

  async refresh() {
    this.panel.access = { kind: "loggedIn" };
    this.panel.tree = sampleTree(this.fixtures, this.settings.view, this.panel.query);
    this.panel.update = this.fixtures.withUpdate.update;
    this.panel.sync = { phase: "idle", failure: null, lastSuccess: this.now };
    this.emitPanel();
  }

  async openTarget(_url: string) {}

  async resizePanel(_height: number) {}

  async openSettings() {}

  async panelClosed() {}

  async permissionChoices() {
    return structuredClone(this.fixtures.permissionChoices);
  }

  async startLogin(_scope: AccessScopeDto) {
    this.panel.access = this.fixtures.showingCode.access;
    this.emitPanel();
  }

  async cancelLogin() {
    this.panel.access = this.panel.account
      ? this.fixtures.panel.access
      : this.fixtures.loggedOut.access;
    this.emitPanel();
  }

  async logOut() {
    this.pushPanelState({
      ...this.fixtures.loggedOut,
      locale: this.panel.locale,
    });
  }

  async loginWithToken(token: string) {
    if (token === "missing-scope") {
      const { access, failure } = missingScope(this.fixtures.failedLogins);
      this.panel.access = access;
      this.emitPanel();
      throw { kind: "failed", failure: structuredClone(failure) } satisfies LoginErrorDto;
    }
    this.panel.account = this.fixtures.panel.account;
    this.panel.avatarUrl = this.fixtures.panel.avatarUrl;
    this.panel.access = this.fixtures.done.access;
    this.emitPanel();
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
    this.emitSettings();
  }

  async setBotTrusted(login: string, trusted: boolean) {
    const bot = this.settings.knownBots.find((bot) => bot.login === login);
    if (bot) bot.trusted = trusted;
    this.emitSettings();
  }

  async setLanguage(preference: LanguagePreferenceDto) {
    if (preference.kind === "matchSystem") this.mockWindow?.localStorage.removeItem(languageKey);
    else this.mockWindow?.localStorage.setItem(languageKey, preference.locale);
    this.applyLanguage(preference);
  }

  private restoreLanguage(locale: string | null) {
    if (locale === null) this.applyLanguage({ kind: "matchSystem" });
    else if (catalogs.has(locale)) this.applyLanguage({ kind: "explicit", locale });
  }

  private applyLanguage(preference: LanguagePreferenceDto) {
    this.settings.language = structuredClone(preference);
    this.settings.locale = this.panel.locale =
      preference.kind === "matchSystem" ? this.fixtures.settings.locale : preference.locale;
    this.emitSettings();
    this.emitPanel();
  }

  async setLaunchAtLogin(enabled: boolean) {
    this.settings.launchAtLogin = enabled;
    this.emitSettings();
  }

  async setShortcut(keys: KeyPressDto) {
    if (keys.code === "KeyK" && keys.modifiers.join() === "control")
      throw { kind: "clash" } satisfies ShortcutErrorDto;
    // The mock uses the raw code as the label and skips domain normalization.
    this.settings.shortcut = { modifiers: [...keys.modifiers], keyLabel: keys.code };
    this.emitSettings();
  }

  async previewPattern(source: string): Promise<PatternPreviewDto> {
    return structuredClone(
      this.fixtures.previews.get(source) ?? {
        slots: [],
        outcome: { kind: "result", groups: [], unmatched: 12 },
      },
    );
  }

  async savePatterns(patterns: PatternRuleDto[]) {
    this.settings.patterns = structuredClone(patterns);
    this.emitSettings();
  }
}
