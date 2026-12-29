import type { AccessScopeDto } from "./generated/AccessScopeDto";
import type { CollapseKeyDto } from "./generated/CollapseKeyDto";
import type { LanguagePreferenceDto } from "./generated/LanguagePreferenceDto";
import type { PanelStateDto } from "./generated/PanelStateDto";
import type { PatternPreviewDto } from "./generated/PatternPreviewDto";
import type { PatternRuleDto } from "./generated/PatternRuleDto";
import type { RepositoryListDto } from "./generated/RepositoryListDto";
import type { RepositoryNameDto } from "./generated/RepositoryNameDto";
import type { SettingsPageDto } from "./generated/SettingsPageDto";
import type { SettingsStateDto } from "./generated/SettingsStateDto";
import type { ShortcutDto } from "./generated/ShortcutDto";
import type { ViewDto } from "./generated/ViewDto";

export interface IpcClient {
  panelState(): Promise<PanelStateDto>;
  setView(view: ViewDto): Promise<void>;
  setSearchQuery(query: string): Promise<void>;
  setCollapsed(key: CollapseKeyDto, collapsed: boolean): Promise<void>;
  refresh(): Promise<void>;
  openTarget(url: string): Promise<void>;
  panelClosed(): Promise<void>;
  resizePanel(height: number): Promise<void>;
  openSettings(page?: SettingsPageDto): Promise<void>;
  startLogin(scope: AccessScopeDto): Promise<void>;
  cancelLogin(): Promise<void>;
  loginWithToken(token: string): Promise<void>;
  logOut(): Promise<void>;
  settingsState(): Promise<SettingsStateDto>;
  repositories(query: string): Promise<RepositoryListDto>;
  setRepositoryMuted(repository: RepositoryNameDto, muted: boolean): Promise<void>;
  setBotTrusted(login: string, trusted: boolean): Promise<void>;
  setLanguage(preference: LanguagePreferenceDto): Promise<void>;
  setLaunchAtLogin(enabled: boolean): Promise<void>;
  setShortcut(keys?: ShortcutDto): Promise<void>;
  savePatterns(patterns: PatternRuleDto[]): Promise<void>;
  previewPattern(source: string): Promise<PatternPreviewDto>;
  onPanelState(listener: (state: PanelStateDto) => void): () => void;
  onSettingsState(listener: (state: SettingsStateDto) => void): () => void;
}
