// @vitest-environment node
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { expect, it, vi } from "vitest";
import { tauriClient } from "./tauriClient";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/event", () => ({ listen: vi.fn() }));

it("sends each command with its wire arguments", async () => {
  await tauriClient.panelState();
  await tauriClient.setView("byRepository");
  await tauriClient.setSearchQuery("retry");
  await tauriClient.setCollapsed(
    { kind: "group", section: { kind: "category", category: "review" }, group: "PLA-482" },
    true,
  );
  await tauriClient.refresh();
  await tauriClient.openTarget("https://github.com/");
  await tauriClient.panelClosed();
  await tauriClient.resizePanel(377.5);
  await tauriClient.openSettings();
  await tauriClient.permissionChoices();
  await tauriClient.startLogin("publicOnly");
  await tauriClient.cancelLogin();
  await tauriClient.loginWithToken("test");
  await tauriClient.logOut();
  await tauriClient.settingsState();
  await tauriClient.repositories("api");
  await tauriClient.setRepositoryMuted({ owner: "acme", name: "api" }, true);
  await tauriClient.setBotTrusted("codecov[bot]", true);
  await tauriClient.setDarkAppearance({ background: 10, text: 90 });
  await tauriClient.setFading({ on: false, days: 45 });
  await tauriClient.setLanguage({ kind: "explicit", locale: "ja" });
  await tauriClient.setLaunchAtLogin(false);
  await tauriClient.setShortcut({ modifiers: ["control"], code: "KeyK" });
  await tauriClient.savePatterns([{ kind: "fillInTemplate", source: "PLA-{id}", enabled: true }]);
  await tauriClient.previewPattern("PLA-{id}");

  expect(vi.mocked(invoke).mock.calls).toEqual([
    ["panel_state"],
    ["set_view", { view: "byRepository" }],
    ["set_search_query", { query: "retry" }],
    [
      "set_collapsed",
      {
        key: { kind: "group", section: { kind: "category", category: "review" }, group: "PLA-482" },
        collapsed: true,
      },
    ],
    ["refresh"],
    ["open_target", { url: "https://github.com/" }],
    ["panel_closed"],
    ["resize_panel", { height: 377.5 }],
    ["open_settings"],
    ["permission_choices"],
    ["start_login", { scope: "publicOnly" }],
    ["cancel_login"],
    ["login_with_token", { token: "test" }],
    ["log_out"],
    ["settings_state"],
    ["repositories", { query: "api" }],
    ["set_repository_muted", { repository: { owner: "acme", name: "api" }, muted: true }],
    ["set_bot_trusted", { login: "codecov[bot]", trusted: true }],
    ["set_dark_appearance", { appearance: { background: 10, text: 90 } }],
    ["set_fading", { fading: { on: false, days: 45 } }],
    ["set_language", { preference: { kind: "explicit", locale: "ja" } }],
    ["set_launch_at_login", { enabled: false }],
    ["set_shortcut", { keys: { modifiers: ["control"], code: "KeyK" } }],
    [
      "save_patterns",
      { patterns: [{ kind: "fillInTemplate", source: "PLA-{id}", enabled: true }] },
    ],
    ["preview_pattern", { source: "PLA-{id}" }],
  ]);
});

it("preserves rejection payloads", async () => {
  const error = { kind: "clash" };
  vi.mocked(invoke).mockRejectedValueOnce(error);
  await expect(tauriClient.setShortcut({ modifiers: ["control"], code: "KeyK" })).rejects.toBe(
    error,
  );
});

it.each([
  ["onPanelState", "panel-state"],
  ["onSettingsState", "settings-state"],
] as const)("unsubscribes %s before registration completes", async (method, name) => {
  let resolve!: (stop: () => void) => void;
  const pending = new Promise<() => void>((done) => {
    resolve = done;
  });
  vi.mocked(listen).mockReturnValueOnce(pending);
  const listener = vi.fn();
  const stop = tauriClient[method](listener);
  const [event, handler] = vi.mocked(listen).mock.calls.at(-1) ?? [];
  expect(event).toBe(name);
  const message = { event: name, id: 1, payload: { locale: "en" } };
  handler?.(message);
  expect(listener).toHaveBeenCalledWith(message.payload);
  stop();
  handler?.(message);
  const unlisten = vi.fn();
  resolve(unlisten);
  await vi.waitFor(() => expect(unlisten).toHaveBeenCalledTimes(1));
  handler?.(message);
  expect(listener).toHaveBeenCalledTimes(1);
});

it("reports a failed subscription and allows later unsubscribe", async () => {
  const error = new Error("registration failed");
  const log = vi.spyOn(console, "error").mockImplementation(() => {});
  try {
    vi.mocked(listen).mockRejectedValueOnce(error);
    const stop = tauriClient.onPanelState(vi.fn());
    await vi.waitFor(() => expect(log).toHaveBeenCalledWith("listen panel-state failed", error));
    stop();
  } finally {
    log.mockRestore();
  }
});
