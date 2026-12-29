import { act, fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { createTranslator, languages } from "@/i18n";
import type { SettingsPageDto } from "@/ipc/generated/SettingsPageDto";
import { IpcProvider } from "@/ipc/IpcProvider";
import { MockClient } from "@/ipc/mockClient";
import { Settings } from "./Settings";

const t = createTranslator("en");

function mount(initialPage?: SettingsPageDto, client = new MockClient()) {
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
  expect(screen.getByRole("switch").getAttribute("aria-checked")).toBe("false");
  unmount();
  expect(unsubscribe).toHaveBeenCalledOnce();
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
  const sidebar = screen.getByRole("navigation", { name: ja("settings.title") });
  for (const page of ["grouping", "muted", "bots", "general", "account"] as const) {
    within(sidebar).getByRole("button", { name: ja(`settings.page.${page}`) });
  }
  screen.getByRole("heading", { name: ja("settings.page.general") });
  screen.getByRole("combobox", { name: ja("settings.general.language") });
  screen.getByRole("switch", { name: ja("settings.general.launch_at_login") });
  screen.getByText(ja("settings.general.shortcut"));
  screen.getByRole("button", { name: ja("settings.general.not_set") });
  const translated = await open(ja);
  await user.keyboard("{Home}");
  await vi.waitFor(() => expect(document.activeElement).toBe(translated[0]));
  await user.keyboard("{Enter}");
  expect((await client.settingsState()).language).toEqual({ kind: "matchSystem" });
  screen.getByRole("heading", { name: t("settings.page.general") });
});

test("launch at login changes immediately", async () => {
  const { user, client } = mount("general");
  await user.click(await screen.findByRole("switch", { checked: true }));
  screen.getByRole("switch", { checked: false });
  expect((await client.settingsState()).launchAtLogin).toBe(false);
});

test("recording uses the physical key and keeps the previous shortcut on a clash", async () => {
  const { user, client } = mount("general");
  const button = await screen.findByRole("button", { name: t("settings.general.not_set") });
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
  expect((await client.settingsState()).shortcut).toEqual({
    modifiers: ["control", "alt", "shift", "meta"],
    key: "1",
  });
  expect(button.textContent).toBe("Ctrl+Alt+Shift+Win+1");
  await user.keyboard(" ");
  await user.keyboard("{Control>}k{/Control}");
  expect((await screen.findByRole("alert")).textContent).toBe(t("settings.general.clash"));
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
  const { user, client } = mount("general");
  const button = await screen.findByRole("button", { name: t("settings.general.not_set") });
  await user.click(button);
  await user.keyboard("{Meta>}k{/Meta}");
  expect(button.textContent).toBe("⌘K");
  vi.spyOn(client, "setShortcut").mockRejectedValueOnce({ kind: "unsupported" });
  await user.click(button);
  await user.keyboard("{Control>}[F5]{/Control}");
  expect(report).toHaveBeenCalledWith({ kind: "unsupported" });
  expect(screen.queryByRole("alert")).toBeNull();
  expect(button.textContent).toBe("⌘K");
});

test("recording ignores modifiers and plain keys and cancels on Escape or blur", async () => {
  const { user, client } = mount("general");
  const save = vi.spyOn(client, "setShortcut");
  const button = await screen.findByRole("button", { name: t("settings.general.not_set") });
  await user.click(button);
  await user.keyboard("{Control}{Shift}k{Enter} ");
  expect(button.textContent).toBe(t("settings.general.record"));
  await user.keyboard("{Escape}");
  expect(button.textContent).toBe(t("settings.general.not_set"));
  await user.click(button);
  await user.tab();
  expect(document.activeElement).not.toBe(button);
  expect(button.textContent).toBe(t("settings.general.not_set"));
  expect(save).not.toHaveBeenCalled();
});

test("account follows avatar updates, falls back on failure and offers both actions", async () => {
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
  fireEvent.error(avatar);
  screen.getByText("M");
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
  await user.click(await screen.findByRole("switch", { name: knownBots[0].login }));
  screen.getByRole("switch", { name: knownBots[0].login, checked: true });
  screen.getByRole("switch", { name: knownBots[1].login, checked: false });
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
