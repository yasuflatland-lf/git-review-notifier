import { act, fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { createTranslator, languages } from "@/i18n";
import type { ShortcutDto } from "@/ipc/generated/ShortcutDto";
import { IpcProvider } from "@/ipc/IpcProvider";
import { MockClient } from "@/ipc/mockClient";
import { dragRegions, showWindow } from "@/testing/title-bar";
import type { SettingsPageId } from "./pages";
import { Settings } from "./Settings";

const t = createTranslator("en");

const launchName = t("settings.general.launch_at_login");
const shortcutName = `${t("settings.general.shortcut")} ${t("settings.general.not_set")}`;

function mount(initialPage?: SettingsPageId, client = new MockClient()) {
  const user = userEvent.setup();
  const { unmount } = render(
    <IpcProvider client={client}>
      <Settings initialPage={initialPage} />
    </IpcProvider>,
  );
  return { user, client, unmount };
}

test("the sidebar switches pages by keyboard and click", async () => {
  const { user } = mount();
  await screen.findByRole("heading", { name: t("settings.page.grouping") });
  await user.tab();
  await user.tab();
  await user.keyboard("{Enter}");
  screen.getByRole("heading", { name: t("settings.page.muted") });
  await user.tab();
  await user.keyboard(" ");
  screen.getByRole("heading", { name: t("settings.page.bots") });
  await user.click(screen.getByRole("button", { name: t("settings.page.account") }));
  screen.getByRole("button", { current: "page", name: t("settings.page.account") });
  screen.getByRole("heading", { name: t("settings.page.account") });
});

test.each([
  ["muted", ["settings.muted.repositories"]],
  ["bots", ["settings.bots.found"]],
  ["general", ["settings.general.display", "settings.general.startup"]],
  ["account", ["settings.account.heading"]],
] as const)("%s is built from headed sections", async (page, keys) => {
  mount(page);
  await screen.findByRole("heading", { level: 2, name: t(`settings.page.${page}`) });
  for (const key of keys) await screen.findByRole("region", { name: t(key) });
  expect(screen.getAllByRole("region")).toHaveLength(keys.length);
});

test("a settings push takes precedence over a late read and unmount unsubscribes", async () => {
  const client = new MockClient();
  const subscribe = client.onSettingsState.bind(client);
  const unsubscribe = vi.fn();
  vi.spyOn(client, "onSettingsState").mockImplementation((listener) => {
    unsubscribe.mockImplementation(subscribe(listener));
    return unsubscribe;
  });
  const { unmount } = mount("general", client);
  expect(screen.queryByRole("heading")).toBeNull();
  await act(() => client.setLaunchAtLogin(false));
  screen.getByRole("switch", { name: launchName, checked: false });
  unmount();
  expect(unsubscribe).toHaveBeenCalledOnce();
});

test("a failed settings read is reported and leaves the window empty", async ({
  onTestFinished,
}) => {
  const client = new MockClient();
  const error = { kind: "loggedOut" };
  vi.spyOn(client, "settingsState").mockRejectedValue(error);
  const report = vi.spyOn(console, "error").mockImplementation(() => {});
  onTestFinished(() => report.mockRestore());
  mount("general", client);
  await vi.waitFor(() => expect(report).toHaveBeenCalledWith(error));
  expect(document.body.textContent).toBe("");
});

test("changing language translates the whole window and keeps the native names in order", async ({
  onTestFinished,
}) => {
  HTMLElement.prototype.scrollIntoView = vi.fn();
  onTestFinished(() => {
    Reflect.deleteProperty(HTMLElement.prototype, "scrollIntoView");
  });
  const { user, client } = mount("general");
  const trigger = await screen.findByRole("combobox", { name: t("settings.general.language") });
  const description = t("settings.general.system_language", { language: "English" });
  screen.getByRole("combobox", { description });
  const ja = createTranslator("ja");
  async function open(translate: typeof t) {
    trigger.focus();
    await user.keyboard("{Enter}");
    const options = await screen.findAllByRole("option");
    expect(options.map((option) => option.textContent)).toEqual([
      translate("settings.general.match_system"),
      ...languages.map(({ name }) => name),
    ]);
    return options;
  }
  const options = await open(t);
  const index = languages.findIndex(({ tag }) => tag === "ja") + 1;
  for (let i = 1; i <= index; i++) {
    await user.keyboard("{ArrowDown}");
    await vi.waitFor(() => expect(document.activeElement).toBe(options[i]));
  }
  await user.keyboard("{Enter}");
  expect((await client.settingsState()).language).toEqual({ kind: "explicit", locale: "ja" });
  expect(trigger.hasAttribute("aria-describedby")).toBe(false);
  const sidebar = screen.getByRole("navigation", { name: ja("settings.title") });
  for (const page of ["grouping", "muted", "bots", "general", "account"] as const) {
    within(sidebar).getByRole("button", { name: ja(`settings.page.${page}`) });
  }
  screen.getByRole("heading", { name: ja("settings.page.general") });
  screen.getByRole("combobox", { name: ja("settings.general.language") });
  screen.getByRole("switch", { name: ja("settings.general.launch_at_login") });
  screen.getByText(ja("settings.general.shortcut"));
  screen.getByRole("button", {
    name: `${ja("settings.general.shortcut")} ${ja("settings.general.not_set")}`,
  });
  const translated = await open(ja);
  await user.keyboard("{Home}");
  await vi.waitFor(() => expect(document.activeElement).toBe(translated[0]));
  await user.keyboard("{Enter}");
  expect((await client.settingsState()).language).toEqual({ kind: "matchSystem" });
  screen.getByRole("heading", { name: t("settings.page.general") });
  screen.getByRole("combobox", { description });
});

test("panel sections sends the selected view and follows settings updates", async ({
  onTestFinished,
}) => {
  HTMLElement.prototype.scrollIntoView = vi.fn();
  onTestFinished(() => {
    Reflect.deleteProperty(HTMLElement.prototype, "scrollIntoView");
  });
  const { user, client } = mount("general");
  const setView = vi.spyOn(client, "setView");
  const name = t("settings.general.panel_sections");
  const description = t("settings.general.sections_for_you");
  const trigger = await screen.findByRole("combobox", { name, description });
  expect(trigger.textContent).toBe(t("panel.view.for_you"));
  trigger.focus();
  await user.keyboard("{Enter}");
  const option = await screen.findByRole("option", { name: t("panel.view.by_repository") });
  await user.keyboard("{ArrowDown}");
  await vi.waitFor(() => expect(document.activeElement).toBe(option));
  await user.keyboard("{Enter}");
  expect(setView).toHaveBeenCalledWith("byRepository");
  screen.getByRole("combobox", { name, description: t("settings.general.sections_by_repository") });
  expect(trigger.textContent).toBe(t("panel.view.by_repository"));

  await act(() => client.setView("forYou"));
  screen.getByRole("combobox", { name, description });
  expect(trigger.textContent).toBe(t("panel.view.for_you"));
});

test("launch at login changes immediately", async () => {
  const { user, client } = mount("general");
  await user.click(await screen.findByRole("switch", { name: launchName, checked: true }));
  screen.getByRole("switch", { name: launchName, checked: false });
  expect((await client.settingsState()).launchAtLogin).toBe(false);
});

test("a failed launch at login change says so until the next change", async () => {
  const { client, user } = mount("general");
  vi.spyOn(client, "setLaunchAtLogin").mockRejectedValueOnce({ kind: "systemFailed" });
  const toggle = await screen.findByRole("switch", { name: launchName });
  await user.click(toggle);
  expect(screen.getByRole("alert").textContent).toBe(t("settings.general.launch_at_login_failed"));
  expect(toggle.getAttribute("aria-checked")).toBe("true");
  await user.click(toggle);
  expect(toggle.getAttribute("aria-checked")).toBe("false");
  expect(screen.queryByRole("alert")).toBeNull();
});

async function mountShortcut() {
  const client = new MockClient();
  const subscribe = vi.spyOn(client, "onSettingsState");
  const save = vi.spyOn(client, "setShortcut");
  const state = await client.settingsState();
  const { user } = mount("general", client);
  const pushShortcut = (shortcut: ShortcutDto) =>
    act(() => subscribe.mock.calls[0][0]({ ...state, shortcut }));
  return { user, save, pushShortcut };
}

test("recording uses the physical key and keeps the previous shortcut on a clash", async () => {
  const { user, save, pushShortcut } = await mountShortcut();
  const button = await screen.findByRole("button", { name: shortcutName });
  button.focus();
  await user.keyboard("{Enter}");
  expect(button.textContent).toBe(t("settings.general.record"));
  expect(
    fireEvent.keyDown(button, {
      code: "Digit1",
      key: "!",
      ctrlKey: true,
      altKey: true,
      shiftKey: true,
      metaKey: true,
    }),
  ).toBe(false);
  const modifiers: ShortcutDto["modifiers"] = ["control", "alt", "shift", "meta"];
  expect(save).toHaveBeenCalledWith({ modifiers, code: "Digit1" });
  pushShortcut({ modifiers, keyLabel: "1" });
  expect(button.textContent).toBe("Ctrl+Alt+Shift+Win+1");
  await user.keyboard(" ");
  await user.keyboard("{Control>}k{/Control}");
  const alert = await screen.findByRole("alert");
  expect(alert.textContent).toBe(t("settings.general.clash"));
  expect(button.textContent).toBe("Ctrl+Alt+Shift+Win+1");
  await user.click(button);
  expect(screen.queryByRole("alert")).toBeNull();
  await user.keyboard("{Alt>}[Space]{/Alt}");
  expect(button.textContent).toBe("Alt+Space");
});

test("macOS displays symbols and unexpected shortcut failures are reported", async ({
  onTestFinished,
}) => {
  const agent = vi.spyOn(navigator, "userAgent", "get").mockReturnValue("Macintosh");
  const report = vi.spyOn(console, "error").mockImplementation(() => {});
  onTestFinished(() => {
    agent.mockRestore();
    report.mockRestore();
  });
  const { user, save, pushShortcut } = await mountShortcut();
  const button = await screen.findByRole("button", { name: shortcutName });
  await user.click(button);
  await user.keyboard("{Meta>}k{/Meta}");
  pushShortcut({ modifiers: ["meta"], keyLabel: "K" });
  expect(button.textContent).toBe("⌘K");
  save.mockRejectedValueOnce({ kind: "unsupported" });
  await user.click(button);
  await user.keyboard("{Control>}[F5]{/Control}");
  expect(screen.getByRole("alert").textContent).toBe(t("settings.general.unsupported"));
  expect(button.textContent).toBe("⌘K");
  expect(report).not.toHaveBeenCalled();
  save.mockRejectedValueOnce({ kind: "systemFailed" });
  await user.click(button);
  await user.keyboard("{Control>}[F5]{/Control}");
  expect(report).toHaveBeenCalledWith({ kind: "systemFailed" });
  expect(screen.queryByRole("alert")).toBeNull();
  expect(button.textContent).toBe("⌘K");
});

test("a late clash cannot replace a successful recording with an alert", async () => {
  const { user, save, pushShortcut } = await mountShortcut();
  let rejectFirst: (reason: unknown) => void;
  const first = new Promise<void>((_, reject) => {
    rejectFirst = reject;
  });
  save.mockReturnValueOnce(first);
  const button = await screen.findByRole("button", { name: shortcutName });
  await user.click(button);
  await user.keyboard("{Control>}k{/Control}");
  await user.click(button);
  await user.keyboard("{Control>}j{/Control}");
  pushShortcut({ modifiers: ["control"], keyLabel: "J" });
  expect(button.textContent).toBe("Ctrl+J");
  await act(async () => rejectFirst({ kind: "clash" }));
  expect(screen.queryByRole("alert")).toBeNull();
});

test("punctuation is displayed as a character and saved by position", async () => {
  const { user, save, pushShortcut } = await mountShortcut();
  const button = await screen.findByRole("button", { name: shortcutName });
  await user.click(button);
  fireEvent.keyDown(button, { code: "Slash", key: "?", shiftKey: true });
  expect(save).toHaveBeenCalledWith({ modifiers: ["shift"], code: "Slash" });
  pushShortcut({ modifiers: ["shift"], keyLabel: "/" });
  expect(button.textContent).toBe("Shift+/");
});

test("Shift+Tab moves focus back while recording", async () => {
  const { user } = mount("general");
  const button = await screen.findByRole("button", { name: shortcutName });
  await user.click(button);
  await user.tab({ shift: true });
  expect(document.activeElement).toBe(screen.getByRole("switch", { name: launchName }));
  expect(button.textContent).toBe(t("settings.general.not_set"));
});

test("Escape cancels recording even with Shift held", async () => {
  const { user, save } = await mountShortcut();
  const button = await screen.findByRole("button", { name: shortcutName });
  await user.click(button);
  await user.keyboard("{Shift>}{Escape}{/Shift}");
  expect(button.textContent).toBe(t("settings.general.not_set"));
  expect(save).not.toHaveBeenCalled();
});

test("blur cancels recording", async () => {
  const { user, save } = await mountShortcut();
  const button = await screen.findByRole("button", { name: shortcutName });
  await user.click(button);
  fireEvent.blur(button);
  expect(button.textContent).toBe(t("settings.general.not_set"));
  expect(save).not.toHaveBeenCalled();
});

test("Grouping shows and saves the new account's patterns after an account change", async () => {
  const client = new MockClient();
  const subscribe = vi.spyOn(client, "onSettingsState");
  const save = vi.spyOn(client, "savePatterns").mockResolvedValue(undefined);
  const { user } = mount("account", client);
  const state = await client.settingsState();
  await screen.findByText(state.account.login);
  const pattern = { kind: "fillInTemplate", source: "NEW-{id}", enabled: true } as const;
  const push = subscribe.mock.calls[0][0];
  act(() => push({ ...state, account: { ...state.account, login: "other" }, patterns: [pattern] }));
  await user.click(screen.getByRole("button", { name: t("settings.page.grouping") }));
  expect(screen.getAllByRole("switch")).toHaveLength(1);
  await user.click(screen.getByRole("switch", { name: pattern.source, checked: true }));
  expect(save).toHaveBeenCalledWith([{ ...pattern, enabled: false }]);
});

test("a failed log out says so until the next attempt", async () => {
  const { user, client } = mount("account");
  const logOut = vi
    .spyOn(client, "logOut")
    .mockRejectedValueOnce({ kind: "systemFailed" })
    .mockResolvedValueOnce(undefined);
  const { account } = await client.settingsState();
  const name = t("settings.account.log_out");
  const button = await screen.findByRole("button", { name });
  expect(screen.queryByRole("alert")).toBeNull();

  await user.click(button);
  expect((await screen.findByRole("alert")).textContent).toBe(t("settings.account.log_out_failed"));
  screen.getByText(account.login);

  await user.click(screen.getByRole("button", { name }));
  expect(screen.queryByRole("alert")).toBeNull();
  expect(logOut).toHaveBeenCalledTimes(2);
});

test("a public-only account can request private repositories", async () => {
  const client = new MockClient();
  vi.spyOn(client, "settingsState").mockResolvedValue({
    ...(await client.settingsState()),
    scope: "publicOnly",
    otherScope: "privateIncluded",
  });
  const login = vi.spyOn(client, "startLogin");
  const { user } = mount("account", client);
  await screen.findByText(t("settings.account.public"));
  await user.click(screen.getByRole("button", { name: t("settings.account.log_in_again") }));
  expect(login).toHaveBeenCalledWith("privateIncluded");
});

test("account follows avatar updates and offers both actions", async ({ onTestFinished }) => {
  vi.stubGlobal(
    "Image",
    class extends EventTarget {
      complete = true;
      naturalWidth = 34;
    },
  );
  onTestFinished(() => {
    vi.unstubAllGlobals();
  });
  const { user, client } = mount("account");
  const login = vi.spyOn(client, "startLogin");
  const logout = vi.spyOn(client, "logOut");
  const { account } = await client.settingsState();
  const panel = await client.panelState();
  await screen.findByText(account.login);
  screen.getByText(account.host);
  screen.getByText(t("settings.account.private"));
  const avatar = await screen.findByAltText("");
  expect(avatar.getAttribute("src")).toBe(panel.avatarUrl);
  act(() => client.pushPanelState({ ...panel, avatarUrl: "/new.png" }));
  expect(screen.getByAltText("").getAttribute("src")).toBe("/new.png");
  await user.click(screen.getByRole("button", { name: t("settings.account.log_in_again") }));
  expect(login).toHaveBeenCalledWith("publicOnly");
  await user.click(screen.getByRole("button", { name: t("settings.account.log_out") }));
  expect(logout).toHaveBeenCalledOnce();
});

test("a bot switch updates only the named bot", async () => {
  const { user, client } = mount("bots");
  const { knownBots } = await client.settingsState();
  const names = knownBots.map(({ login }) => `${t("settings.bots.switch")} ${login}`);
  await user.click(await screen.findByRole("switch", { name: names[0] }));
  screen.getByRole("switch", { name: names[0], checked: true });
  screen.getByRole("switch", { name: names[1], checked: false });
  expect((await client.settingsState()).knownBots[0].trusted).toBe(true);
});

test("no known bots shows the empty state", async () => {
  const client = new MockClient();
  vi.spyOn(client, "settingsState").mockResolvedValue({
    ...(await client.settingsState()),
    knownBots: [],
  });
  mount("bots", client);
  await screen.findByText(t("settings.bots.empty"));
  expect(screen.queryByRole("switch")).toBeNull();
});

test("on macOS the sidebar strip and the page header drag the window, and search stays a control", async () => {
  showWindow("settings", "macos");
  mount("muted");
  const search = await screen.findByRole("button", { name: t("settings.muted.search.button") });
  const regions = dragRegions();
  expect(regions).toHaveLength(2);
  expect(regions.some((region) => region.tagName === "HEADER" && region.contains(search))).toBe(
    true,
  );
  expect(search.hasAttribute("data-tauri-drag-region")).toBe(false);
});

test("on Windows nothing in the page drags the window", async () => {
  showWindow("settings", "windows");
  mount("muted");
  await screen.findByRole("button", { name: t("settings.muted.search.button") });
  expect(dragRegions()).toHaveLength(0);
});

test("on macOS the window can be dragged while settings cannot be read", async ({
  onTestFinished,
}) => {
  showWindow("settings", "macos");
  const client = new MockClient();
  vi.spyOn(client, "settingsState").mockRejectedValue({ kind: "loggedOut" });
  const report = vi.spyOn(console, "error").mockImplementation(() => {});
  onTestFinished(() => report.mockRestore());
  mount("general", client);
  await vi.waitFor(() => expect(report).toHaveBeenCalled());
  expect(dragRegions()).toHaveLength(1);
});
