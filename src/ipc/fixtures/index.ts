import type { LoginFailureDto } from "../generated/LoginFailureDto";
import type { LoginStateDto } from "../generated/LoginStateDto";
import type { PanelStateDto } from "../generated/PanelStateDto";
import type { PatternPreviewDto } from "../generated/PatternPreviewDto";
import type { PermissionChoiceDto } from "../generated/PermissionChoiceDto";
import type { RepositoryEntryDto } from "../generated/RepositoryEntryDto";
import type { SettingsStateDto } from "../generated/SettingsStateDto";
import type { SyncFailureDto } from "../generated/SyncFailureDto";
import { api, createTrees, legacy, marked, platform, web } from "./trees";

export const plaSource = "PLA-{id} {n}/{total}";
export const opsSource = "OPS-{id} part {n}";

export function createFixtures(now = Date.now()) {
  const { trees, retry, pla, ops } = createTrees(now);
  const account = { host: "github.com", login: "mika" };
  const permissionChoices: PermissionChoiceDto[] = [
    {
      scope: "privateIncluded",
      scopeName: "repo",
      tokenUrl: "https://github.com/settings/tokens/new?scopes=repo",
    },
    {
      scope: "publicOnly",
      scopeName: "public_repo",
      tokenUrl: "https://github.com/settings/tokens/new?scopes=public_repo",
    },
  ];
  const darkAppearance = { background: 50, text: 50 };
  const settings: SettingsStateDto = {
    locale: "en",
    account,
    darkAppearance,
    defaultDarkAppearance: { ...darkAppearance },
    fading: { on: true, days: 30 },
    fadeDaysRange: { min: 1, max: 365 },
    scope: "privateIncluded",
    otherScope: "publicOnly",
    patterns: [
      { kind: "fillInTemplate", source: plaSource, enabled: true },
      { kind: "fillInTemplate", source: opsSource, enabled: true },
    ],
    knownBots: [
      { login: "codecov[bot]", trusted: false },
      { login: "renovate[bot]", trusted: false },
    ],
    language: { kind: "matchSystem" },
    view: "forYou",
    launchAtLogin: true,
    shortcut: null,
  };
  const panel: PanelStateDto = {
    locale: "en",
    darkAppearance,
    access: { kind: "loggedIn" },
    account,
    avatarUrl: "https://github.com/mika.png",
    query: "",
    badge: 7,
    tree: trees.forYou,
    sync: { phase: "idle", failure: null, lastSuccess: now - 60000 },
    truncated: false,
    update: null,
  };
  const withUpdate = {
    ...panel,
    update: {
      version: "0.3.0",
      url: "https://github.com/yasuflatland-lf/git-review-notifier/releases/tag/v0.3.0",
    },
  } satisfies PanelStateDto;
  const empty: PanelStateDto = {
    ...panel,
    badge: 0,
    tree: { toDo: [], watching: [], watchingHasNewActivity: false, matchCount: null },
  };
  const firstSync: PanelStateDto = {
    ...empty,
    sync: { phase: "firstSync", failure: null, lastSuccess: null },
  };
  const syncFailures: SyncFailureDto[] = [
    { kind: "offline" },
    { kind: "loginExpired" },
    { kind: "loginRevoked" },
    { kind: "rateLimited", reset: now + 900000 },
    { kind: "gitHubFailing" },
  ];
  const failedSyncs = syncFailures.map(
    (failure): PanelStateDto => ({ ...panel, sync: { ...panel.sync, failure } }),
  );
  const loggedOut: PanelStateDto = {
    ...empty,
    account: null,
    avatarUrl: null,
    access: { kind: "login", state: { kind: "idle" } },
    sync: { phase: "idle", failure: null, lastSuccess: null },
  };
  const code: LoginStateDto = {
    kind: "showingCode",
    userCode: "ABCD-EFGH",
    verificationUrl: "https://github.com/login/device",
    expiresAt: now + 900000,
  };
  // ShowingCode also covers the wait while the user approves in the browser.
  const showingCode: PanelStateDto = { ...loggedOut, access: { kind: "login", state: code } };
  const done: PanelStateDto = { ...firstSync, access: { kind: "login", state: { kind: "done" } } };
  const loginFailures: LoginFailureDto[] = [
    { kind: "denied" },
    { kind: "missingScope", scope: "privateIncluded" },
    { kind: "notConfigured" },
    { kind: "offline" },
    { kind: "unavailable" },
  ];
  const failedLogins = loginFailures.map(
    (failure): PanelStateDto => ({
      ...loggedOut,
      access: { kind: "login", state: { kind: "failed", failure } },
    }),
  );

  const repositories: RepositoryEntryDto[] = [
    { repository: api, name: marked("acme/api"), openPullRequests: 5, muted: false },
    { repository: legacy, name: marked("acme/legacy-billing"), openPullRequests: 0, muted: true },
    { repository: platform, name: marked("acme/platform"), openPullRequests: 4, muted: false },
    { repository: web, name: marked("acme/web"), openPullRequests: 2, muted: true },
  ];
  const id = { start: 4, end: 8 };
  const previews = new Map<string, PatternPreviewDto>([
    [
      plaSource,
      {
        slots: [id, { start: 9, end: 12 }, { start: 13, end: 20 }],
        outcome: {
          kind: "result",
          groups: [
            { key: "PLA-482", label: "PLA-482", count: 3, repository: platform, members: pla },
          ],
          unmatched: 9,
        },
      },
    ],
    [
      opsSource,
      {
        slots: [id, { start: 14, end: 17 }],
        outcome: {
          kind: "result",
          groups: [{ key: "OPS-17", label: "OPS-17", count: 2, repository: web, members: ops }],
          unmatched: 10,
        },
      },
    ],
    ["", { slots: [], outcome: { kind: "rejected", error: { kind: "missingId" } } }],
    ["PLA-", { slots: [], outcome: { kind: "rejected", error: { kind: "missingId" } } }],
    [
      "PLA-{id}{id}",
      {
        slots: [id, { start: 8, end: 12 }],
        outcome: { kind: "rejected", error: { kind: "duplicateSlot" } },
      },
    ],
    [
      "PLA-{id} {total}",
      {
        slots: [id, { start: 9, end: 16 }],
        outcome: { kind: "rejected", error: { kind: "totalWithoutN" } },
      },
    ],
    [
      "{id}",
      {
        slots: [{ start: 0, end: 4 }],
        outcome: { kind: "rejected", error: { kind: "nothingBeforeId" } },
      },
    ],
    [
      "PLA-{id} {x}",
      { slots: [id], outcome: { kind: "rejected", error: { kind: "unknownSlot" } } },
    ],
  ]);
  return structuredClone({
    panel,
    withUpdate,
    settings,
    trees,
    retry,
    empty,
    firstSync,
    failedSyncs,
    permissionChoices,
    loggedOut,
    showingCode,
    done,
    failedLogins,
    repositories,
    previews,
  });
}
