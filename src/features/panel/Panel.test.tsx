import { act, createEvent, fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { createFixtures } from "@/ipc/fixtures";
import { IpcProvider } from "@/ipc/IpcProvider";
import { MockClient } from "@/ipc/mockClient";
import { Panel } from "./Panel";

const now = new Date(2026, 11, 29, 12, 5).getTime();
const fixtures = createFixtures(now);
const title = "Fix token refresh race";
const url = "https://github.com/acme/api/pull/1412";
const scroll = vi.fn();
let resize: (height: number) => void;
const disconnect = vi.fn();

beforeEach(() => {
  scroll.mockClear();
  disconnect.mockClear();
  vi.stubGlobal(
    "ResizeObserver",
    class {
      constructor(private callback: ResizeObserverCallback) {}
      observe(element: HTMLElement) {
        if (element.dataset.testid === "panel") {
          resize = (height) =>
            this.callback([{ contentRect: { height } } as ResizeObserverEntry], this);
        }
      }
      unobserve() {}
      disconnect = disconnect;
    },
  );
  HTMLElement.prototype.scrollIntoView = scroll;
});
afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
  delete (HTMLElement.prototype as Partial<HTMLElement>).scrollIntoView;
});

function mount(client: MockClient) {
  return render(
    <IpcProvider client={client}>
      <Panel />
    </IpcProvider>,
  );
}
async function setup(initial = fixtures.panel) {
  const client = new MockClient(now, initial);
  await act(async () => {
    mount(client);
  });
  return client;
}
function key(
  key: string,
  options: KeyboardEventInit = {},
  target = document.activeElement ?? document.body,
) {
  return fireEvent.keyDown(target, { key, ...options });
}
function selected() {
  return document.querySelector<HTMLElement>("[data-selected]");
}
function button(name: string | RegExp) {
  return screen.getByRole("button", { name });
}
function input() {
  return screen.getByRole<HTMLInputElement>("textbox");
}
function type(text: string) {
  fireEvent.change(input(), { target: { value: text } });
}

test("the minute timer fades a row without a new panel state", async () => {
  vi.useFakeTimers({ now });
  const state = structuredClone(fixtures.panel);
  const entry = state.tree.toDo[0].entries[1];
  if (entry.kind !== "row") throw Error("Expected a row");
  entry.row.fadesAt = now + 60_000;
  await setup(state);
  const row = () => screen.getByText(entry.row.title.text).closest(".row-faded");
  expect(row()).toBeNull();
  act(() => vi.advanceTimersByTime(60_000));
  expect(row()).not.toBeNull();
});

test("Panel draws nothing until state arrives", async () => {
  const client = new MockClient(now);
  vi.spyOn(client, "panelState").mockReturnValue(new Promise(() => {}));
  mount(client);
  const panel = screen.getByTestId("panel");
  expect(panel.hasChildNodes()).toBe(false);
  await act(async () => client.pushPanelState(fixtures.panel));
  button(/^Fix token refresh race /);
});

test("the first push wins over a late snapshot and unmount unsubscribes", async () => {
  const client = new MockClient(now);
  const unsubscribe = vi.fn();
  const subscribe = client.onPanelState.bind(client);
  vi.spyOn(client, "onPanelState").mockImplementation((listener) => {
    const stop = subscribe(listener);
    return () => {
      stop();
      unsubscribe();
    };
  });
  const view = mount(client);
  await act(async () => client.pushPanelState(fixtures.empty));
  screen.getByText("Nothing needs you right now");
  view.unmount();
  expect(unsubscribe).toHaveBeenCalledOnce();
  expect(disconnect).toHaveBeenCalled();
});

test("reports growing and shrinking content, rounded up", async () => {
  const client = await setup();
  const resizePanel = vi.spyOn(client, "resizePanel");
  for (const [height, expected] of [
    [180.1, 181],
    [240, 240],
  ]) {
    resize(height);
    expect(resizePanel).toHaveBeenLastCalledWith(expected);
  }
});

test("a click opens the target and then closes the panel", async () => {
  const client = await setup();
  const closed = vi.spyOn(client, "panelClosed");
  const open = vi.spyOn(client, "openTarget");
  key("ArrowRight");
  const targets = [
    [button(/^Fix token refresh race /), `${url}#pullrequestreview-2201`],
    [button("acme/api #1412 yours"), url],
    [button(/mika.*Changes requested/), `${url}#pullrequestreview-2201`],
  ] as const;
  for (const [element, expected] of targets) {
    await act(async () => {
      fireEvent.click(element);
    });
    expect(open).toHaveBeenLastCalledWith(expected);
    expect(open.mock.invocationCallOrder.at(-1)).toBeLessThan(
      closed.mock.invocationCallOrder.at(-1) ?? 0,
    );
  }
  expect(closed).toHaveBeenCalledTimes(targets.length);
});

test("failed commands leave the panel usable and a failed open keeps it open", async () => {
  const client = await setup();
  const log = vi.spyOn(console, "error").mockImplementation(() => {});
  const errors = [new Error("open"), new Error("refresh"), new Error("resize")];
  vi.spyOn(client, "openTarget").mockRejectedValueOnce(errors[0]);
  vi.spyOn(client, "refresh").mockRejectedValue(errors[1]);
  vi.spyOn(client, "resizePanel").mockRejectedValue(errors[2]);
  const close = vi.spyOn(client, "panelClosed");
  await act(async () => {
    key("Enter");
    key("r", { ctrlKey: true });
    resize(100);
  });
  for (const error of errors) expect(log).toHaveBeenCalledWith(error);
  expect(close).not.toHaveBeenCalled();
  expect(selected()?.textContent).toContain(title);
  await act(async () => {
    key("Enter");
  });
  expect(close).toHaveBeenCalledOnce();
});

test("heading clicks and arrows toggle only the requested section or group", async () => {
  const client = await setup();
  const open = vi.spyOn(client, "openTarget");
  const collapse = vi.spyOn(client, "setCollapsed");
  for (const heading of [button(/PLA-482/), button(/Review 3/)]) {
    fireEvent.pointerMove(heading);
    expect(selected()).toBe(heading);
    key("Enter");
    expect(heading.getAttribute("aria-expanded")).toBe("true");
    fireEvent.click(heading);
    expect(heading.getAttribute("aria-expanded")).toBe("false");
    key("ArrowLeft");
    key("ArrowRight");
    expect(heading.getAttribute("aria-expanded")).toBe("true");
    key("ArrowLeft");
    fireEvent.click(heading);
    expect(heading.getAttribute("aria-expanded")).toBe("true");
  }
  expect(collapse.mock.calls.map(([, value]) => value)).toEqual([
    true,
    false,
    true,
    false,
    true,
    false,
    true,
    false,
  ]);
  expect(open.mock.calls.flat()).toEqual([]);
});

test("selection follows the pointer and keys, survives a new tree and resets on focus or removal", async () => {
  const client = await setup();
  expect(selected()?.textContent).toContain(title);
  fireEvent.pointerMove(button(/^2\/3 Add retry policy type /));
  act(() => client.pushPanelState(fixtures.panel));
  expect(selected()?.textContent).toContain("Add retry policy type");
  act(() =>
    client.pushPanelState({
      ...fixtures.panel,
      tree: fixtures.trees.byRepository,
    }),
  );
  expect(document.activeElement).toBe(input());
  expect(selected()?.textContent).toContain("Add retry policy type");
  fireEvent.focus(window);
  expect(selected()?.textContent).toContain("Add audit log export");
  act(() =>
    client.pushPanelState({ ...fixtures.panel, tree: fixtures.retry.forYou, query: "retry" }),
  );
  expect(selected()?.textContent).toContain("Wire retry into webhook sender");
  key("ArrowUp");
  expect(selected()).toBe(button(/PLA-482/));
  expect(scroll).toHaveBeenCalledWith({ block: "nearest" });
});

test("Enter acts on the selection even with focus on tabs, headings or footer buttons", async () => {
  const client = await setup();
  const open = vi.spyOn(client, "openTarget");
  const openSettings = vi.spyOn(client, "openSettings");
  const tab = screen.getByRole("tab", { name: "To do 7" });
  tab.focus();
  key("ArrowRight");
  key("ArrowRight");
  expect(selected()).toBe(button("acme/api #1412 yours"));
  expect(key("ArrowDown")).toBe(false);
  expect(selected()).toBe(button(/mika.*Changes requested/));
  await act(async () => {
    key("Enter");
  });
  button(/Review 3/).focus();
  key("ArrowUp");
  await act(async () => {
    key("Enter");
  });
  fireEvent.click(triangle("Bump retry default to 3"));
  fireEvent.pointerMove(button("Ready to merge"));
  button(/Settings/).focus();
  await act(async () => {
    key("Enter");
  });
  expect(open.mock.calls.flat()).toEqual([
    `${url}#pullrequestreview-2201`,
    url,
    "https://github.com/acme/api/pull/1398",
  ]);
  expect(openSettings).toHaveBeenCalledTimes(0);
});

test("opening and closing search, no matches and tab shortcuts", async () => {
  const client = await setup();
  const close = vi.spyOn(client, "panelClosed");
  const user = userEvent.setup();
  await user.click(button("Search"));
  expect(screen.queryByRole("tab")).toBeNull();
  type("retry");
  screen.getByText("4 matches");
  input().setSelectionRange(2, 2);
  await user.keyboard("{ArrowLeft}{ArrowDown}");
  expect(input().selectionStart).toBe(1);
  await user.keyboard("{ArrowRight}{ArrowUp}");
  expect(input().selectionStart).toBe(2);
  expect(key("Tab")).toBe(false);
  expect((await client.settingsState()).view).toBe("forYou");
  expect(key("Tab", { shiftKey: true })).toBe(false);
  expect((await client.settingsState()).view).toBe("forYou");
  expect(input().value).toBe("retry");
  expect(document.activeElement).toBe(input());
  await user.click(button("Close search"));
  expect((await client.panelState()).query).toBe("");
  expect(document.activeElement).toBe(input());
  key("x", {}, document.body);
  screen.getByText("No pull request matches “x”");
  await user.click(screen.getAllByRole("button", { name: "Close search" })[1]);
  expect((await client.panelState()).query).toBe("");
  key("x");
  key("Escape");
  expect(close).not.toHaveBeenCalled();
  screen.getByRole("tab", { name: "To do 7" });
  key("Escape");
  expect(close).toHaveBeenCalledOnce();
});

test("late echoes do not replace input and blur clears search", async () => {
  const client = await setup();
  const send = vi.spyOn(client, "setSearchQuery").mockResolvedValue();
  key("r");
  await userEvent.keyboard("et");
  act(() => client.pushPanelState({ ...fixtures.panel, query: "r" }));
  await userEvent.keyboard("ry");
  expect(input().value).toBe("retry");
  fireEvent.blur(window);
  expect(input().value).toBe("");
  expect(send.mock.calls.flat()).toEqual(["r", "re", "ret", "retr", "retry", ""]);
  screen.getByRole("tab", { name: "To do 7" });
});

test("composition starts in the closed field after a click and commits once", async () => {
  const client = await setup();
  const open = vi.spyOn(client, "openTarget");
  const send = vi.spyOn(client, "setSearchQuery");
  const field = input();
  expect(document.activeElement).toBe(field);
  await userEvent.click(button(/Settings/));
  expect(document.activeElement).toBe(field);
  fireEvent.compositionStart(field);
  expect(input()).toBe(field);
  expect(screen.queryByRole("tab")).toBeNull();
  type("a");
  for (const name of ["Enter", "Escape", "Tab", "ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight"])
    key(name);
  expect(send).not.toHaveBeenCalled();
  expect(selected()?.textContent).toContain(title);
  expect(open.mock.calls.flat()).toEqual([]);
  expect((await client.settingsState()).view).toBe("forYou");
  type("accent");
  fireEvent.compositionEnd(field);
  expect(send).toHaveBeenCalledExactlyOnceWith("accent");
});

test("AltGr characters enter search even when the keyboard reports Ctrl and Alt", async () => {
  const client = await setup();
  const event = createEvent.keyDown(input(), { key: "@", ctrlKey: true, altKey: true });
  Object.defineProperty(event, "getModifierState", {
    value: (name: string) => name === "AltGraph",
  });
  fireEvent(input(), event);
  expect(input().value).toBe("@");
  expect((await client.panelState()).query).toBe("@");
});

// Rust handles the system-wide shortcut in issue #23.
test("footer clicks, Ctrl and Command shortcuts, and printable Option characters", async () => {
  const client = await setup();
  const openSettings = vi.spyOn(client, "openSettings");
  screen.getByText("Ctrl+R");
  screen.getByText("Ctrl+,");
  const refresh = vi.spyOn(client, "refresh");
  fireEvent.click(button(/Refresh/));
  fireEvent.click(button(/Settings/));
  for (const mod of [{ ctrlKey: true }, { metaKey: true }]) {
    key("k", mod);
    screen.getByRole("tab", { name: "To do 7" });
    expect(key("f", mod)).toBe(false);
    expect(key("R", mod)).toBe(false);
    expect(key(",", mod)).toBe(false);
    key("Escape");
  }
  expect(refresh).toHaveBeenCalledTimes(3);
  expect(openSettings).toHaveBeenCalledTimes(3);
  key("ø", { altKey: true });
  expect(input().value).toBe("ø");
});

test("first sync placeholders give way to the first row and later sync keeps the list", async () => {
  const client = await setup(fixtures.firstSync);
  expect(
    document.querySelectorAll('[aria-hidden="true"]:has(> [data-slot="skeleton"])'),
  ).toHaveLength(3);
  expect(selected()).toBeNull();
  expect(screen.queryByRole("progressbar")).toBeNull();
  expect(screen.queryByText("Updating...")).toBeNull();
  await act(() => client.refresh());
  expect(selected()?.textContent).toContain(title);
  act(() =>
    client.pushPanelState({
      ...fixtures.panel,
      sync: { ...fixtures.panel.sync, phase: "syncing" },
      truncated: true,
    }),
  );
  screen.getByRole("progressbar", { name: "Updating..." });
  screen.getByText(title);
  const limit = screen.getByText("Some older pull requests are not shown");
  expect(
    limit
      .closest('[data-slot="scroll-area-viewport"]')
      ?.textContent?.endsWith(limit.textContent ?? ""),
  ).toBe(true);
});

test("a sync on an empty tab changes the footer and keeps the time in the tab", async () => {
  vi.useFakeTimers();
  vi.setSystemTime(now);
  await setup({
    ...fixtures.empty,
    sync: { ...fixtures.empty.sync, phase: "syncing", lastSuccess: now - 60_000 },
  });
  within(screen.getByRole("contentinfo")).getByText("Updating...");
  expect(screen.getAllByText("Updated 1m ago")).toHaveLength(1);
});

test("focus and new panel states refresh times without a timer tick", async () => {
  vi.useFakeTimers();
  vi.setSystemTime(now);
  const client = await setup();
  fireEvent.blur(window);
  vi.setSystemTime(now + 10 * 60000);
  fireEvent.focus(window);
  screen.getByText("Updated 11m ago");
  vi.setSystemTime(now + 15 * 60000);
  act(() => client.pushPanelState(fixtures.empty));
  expect(screen.getAllByText("Updated 16m ago")).toHaveLength(2);
});

test("relative times tick without IPC, including the empty state detail", async () => {
  vi.useFakeTimers();
  vi.setSystemTime(now);
  const client = await setup();
  key("ArrowRight");
  expect(screen.getAllByText("5m")).toHaveLength(2);
  act(() => vi.advanceTimersByTime(60000));
  expect(screen.getAllByText("6m")).toHaveLength(2);
  screen.getByText("Updated 2m ago");
  act(() => client.pushPanelState(fixtures.empty));
  screen.getByText("Nothing needs you right now");
  expect(screen.getAllByText("Updated 2m ago")).toHaveLength(2);
  act(() => vi.advanceTimersByTime(60000));
  expect(screen.getAllByText("Updated 3m ago")).toHaveLength(2);
});

test("the update notice shows the version and Download opens the release page", async () => {
  const client = await setup(fixtures.withUpdate);
  const open = vi.spyOn(client, "openTarget");
  const close = vi.spyOn(client, "panelClosed");
  const notice = within(screen.getByRole("status"));
  notice.getByText("Version 0.3.0 is available.");
  await userEvent.click(notice.getByRole("button", { name: "Download" }));
  expect(open).toHaveBeenCalledExactlyOnceWith(fixtures.withUpdate.update.url);
  expect(close).toHaveBeenCalledOnce();
});

test("the login screen hides the update notice", async () => {
  await setup({ ...fixtures.loggedOut, update: fixtures.withUpdate.update });
  button("Log in with a token");
  expect(screen.queryByText("Version 0.3.0 is available.")).toBeNull();
  expect(screen.queryByRole("button", { name: "Download" })).toBeNull();
});

test("an offline failure hides the update notice until the failure clears", async () => {
  const client = await setup({ ...fixtures.withUpdate, sync: fixtures.failedSyncs[0].sync });
  expect(screen.getByRole("alert").textContent).toContain("offline");
  expect(screen.queryByRole("status")).toBeNull();
  expect(screen.queryByRole("button", { name: "Download" })).toBeNull();
  act(() => client.pushPanelState(fixtures.withUpdate));
  expect(screen.queryByRole("alert")).toBeNull();
  button("Download");
});

test("Down selects Download on an empty list and Enter opens the release page", async () => {
  const client = await setup({ ...fixtures.empty, update: fixtures.withUpdate.update });
  const open = vi.spyOn(client, "openTarget");
  expect(selected()).toBeNull();
  key("ArrowDown");
  expect(selected()).toBe(button("Download"));
  await act(async () => {
    key("Enter");
  });
  expect(open).toHaveBeenCalledExactlyOnceWith(fixtures.withUpdate.update.url);
});

test("Download stays visible and selected when switching to an empty Watching tab", async () => {
  const client = await setup({
    ...fixtures.withUpdate,
    tree: { ...fixtures.empty.tree, toDo: fixtures.panel.tree.toDo },
  });
  const open = vi.spyOn(client, "openTarget");
  key("ArrowUp");
  key("ArrowUp");
  expect(selected()).toBe(button("Download"));
  key("Tab");
  screen.getByText("Nothing to watch right now");
  expect(selected()).toBe(button("Download"));
  await act(async () => {
    key("Enter");
  });
  expect(open).toHaveBeenCalledExactlyOnceWith(fixtures.withUpdate.update.url);
});

test("the panel shows no banner without an update or failure", async () => {
  await setup();
  expect(screen.queryByRole("status")).toBeNull();
  expect(screen.queryByRole("alert")).toBeNull();
});

test("failures retain rows, show local clock times and put the banner action first", async () => {
  vi.useFakeTimers({ now });
  const [offline, , , rateLimit, github] = fixtures.failedSyncs;
  const client = await setup(offline);
  screen.getByText(title);
  within(screen.getByRole("contentinfo")).getByText("Last updated 12:04");
  expect(screen.getByRole("alert").textContent).toContain("offline");
  expect(within(screen.getByRole("alert")).queryByRole("button")).toBeNull();
  act(() => client.pushPanelState(rateLimit));
  expect(screen.getByRole("alert").textContent).toContain("Updates resume at 12:20");
  expect(within(screen.getByRole("alert")).queryByRole("button")).toBeNull();
  act(() => client.pushPanelState(github));
  const refresh = within(screen.getByRole("alert")).getByRole("button", { name: "Refresh" });
  key("ArrowUp");
  expect(selected()).toBe(button(/Reply or fix/));
  key("ArrowUp");
  expect(selected()).toBe(refresh);
  key("ArrowDown");
  fireEvent.pointerMove(refresh);
  expect(selected()).toBe(refresh);
  key("Enter");
  expect(screen.queryByRole("alert")).toBeNull();
  within(screen.getByRole("contentinfo")).getByText("Updated just now");
  expect(selected()?.textContent).toContain(title);
});

test.each([1, 2])("login failure %i restarts login with the saved scope", async (index) => {
  const client = await setup(fixtures.failedSyncs[index]);
  const login = vi.spyOn(client, "startLogin");
  await act(async () => {
    fireEvent.click(button("Log in again"));
  });
  expect(login).toHaveBeenCalledExactlyOnceWith(fixtures.settings.scope);
  screen.getByRole("button", { name: "Copy and open browser" });
});

test("a panel update preserves token focus", async () => {
  const client = await setup(fixtures.loggedOut);
  const user = userEvent.setup();
  vi.spyOn(client, "loginWithToken").mockReturnValue(new Promise(() => {}));
  button("Log in with a token").focus();
  await user.keyboard("{Enter}");
  const field = screen.getByLabelText<HTMLInputElement>("Personal access token (classic)");
  expect(document.activeElement).toBe(field);
  await user.keyboard("token{Enter}");
  act(() => client.pushPanelState({ ...fixtures.loggedOut }));
  expect(document.activeElement).toBe(field);
  expect(field.readOnly).toBe(true);
});

test("the login slot owns typing and Tab, while Escape closes the panel", async () => {
  const client = await setup(fixtures.loggedOut);
  const close = vi.spyOn(client, "panelClosed");
  await userEvent.click(button("Log in with a token"));
  const field = screen.getByLabelText<HTMLInputElement>("Personal access token (classic)");
  await userEvent.type(field, "token");
  expect(field.value).toBe("token");
  expect(key("Tab")).toBe(true);
  expect(key("Escape")).toBe(false);
  expect(close).toHaveBeenCalledOnce();
});

test("locale and platform determine the labels and shortcut key caps", async () => {
  vi.spyOn(navigator, "userAgent", "get").mockReturnValue(
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko)",
  );
  const client = await setup();
  screen.getByText("⌘R");
  screen.getByText("⌘,");
  await act(() => client.setLanguage({ kind: "explicit", locale: "ja" }));
  expect(screen.queryByText("To do")).toBeNull();
});

test("opening a search result closes the field and clears the query", async () => {
  const client = await setup();
  const open = vi.spyOn(client, "openTarget");
  key("f", { metaKey: true });
  type("retry");
  await act(async () => {
    key("Enter");
  });
  expect(open.mock.calls.flat()).toEqual(["https://github.com/acme/platform/pull/903"]);
  expect((await client.panelState()).query).toBe("");
  screen.getByRole("tab", { name: "To do 7" });
});

test.each([null, fixtures.failedSyncs[0].sync.failure])(
  "idle before the first success with failure %j keeps the footer without an all-clear",
  async (failure) => {
    await setup({ ...fixtures.empty, sync: { phase: "idle", lastSuccess: null, failure } });
    screen.getByRole("contentinfo");
    expect(Boolean(screen.queryByRole("alert"))).toBe(Boolean(failure));
    expect(screen.queryByText("Nothing needs you right now")).toBeNull();
  },
);

test.each(["Escape", "erase", "spaces"])(
  "%s hides stale zero matches until the next tree",
  async (edit) => {
    const client = await setup();
    key("x");
    screen.getByText(/No pull request matches/);
    vi.spyOn(client, "setSearchQuery").mockResolvedValue();
    if (edit === "Escape") key("Escape");
    else type(edit === "erase" ? "" : "   ");
    expect(screen.queryByText(/No pull request matches|Nothing needs you/)).toBeNull();
  },
);

test("the focused input identifies the selected button across navigation and tree changes", async () => {
  const state = structuredClone(fixtures.failedSyncs[4]);
  for (const section of state.tree.toDo)
    for (const entry of section.entries)
      if (entry.kind === "group") entry.group.key += " with spaces";
  const client = await setup(state);
  const field = input();
  function active(target: HTMLElement) {
    expect(document.activeElement).toBe(field);
    const id = field.getAttribute("aria-activedescendant");
    expect(id).toMatch(/^\S+$/);
    expect(document.getElementById(id ?? "")).toBe(target);
    expect(document.getElementById(field.getAttribute("aria-controls") ?? "")).toBe(
      target.closest('[data-slot="scroll-area-viewport"]'),
    );
  }
  active(button(/^Fix token refresh race /));
  key("ArrowRight");
  key("ArrowRight");
  active(button("acme/api #1412 yours"));
  key("ArrowDown");
  active(button(/mika.*Changes requested/));
  key("ArrowUp");
  active(button("acme/api #1412 yours"));
  key("ArrowLeft");
  active(button(/^Fix token refresh race /));
  key("ArrowUp");
  active(button(/Reply or fix/));
  key("ArrowUp");
  active(within(screen.getByRole("alert")).getByRole("button"));
  fireEvent.click(triangle("Bump retry default to 3"));
  for (const name of [/PLA-482/, "Ready to merge", /^2\/3 Add retry policy type /]) {
    fireEvent.pointerMove(button(name));
    active(button(name));
  }
  act(() =>
    client.pushPanelState({
      ...fixtures.panel,
      tree: fixtures.trees.byRepository,
    }),
  );
  active(button(/^2\/3 Add retry policy type /));
  act(() => client.pushPanelState(fixtures.empty));
  expect(field.hasAttribute("aria-activedescendant")).toBe(false);
});

function pendingOpen(client: MockClient) {
  let finish!: () => void;
  const pending = new Promise<void>((resolve) => {
    finish = resolve;
  });
  const open = vi.spyOn(client, "openTarget").mockReturnValue(pending);
  const close = vi.spyOn(client, "panelClosed");
  return { finish, open, close };
}

test("held Enter is consumed without opening a target", async () => {
  const client = await setup();
  const open = vi.spyOn(client, "openTarget");
  const bubbled = vi.fn();
  const field = input();
  field.addEventListener("keydown", bubbled);
  expect(key("Enter", { repeat: true })).toBe(false);
  expect(bubbled).not.toHaveBeenCalled();
  expect(open.mock.calls.flat()).toEqual([]);
});

test("pending opens ignore clicks and Enter and still close after browser blur", async () => {
  const { finish, open, close } = pendingOpen(await setup());
  key("Enter");
  key("Enter");
  fireEvent.click(triangle("Bump retry default to 3"));
  fireEvent.click(button("Ready to merge"));
  fireEvent.blur(window);
  expect(open).toHaveBeenCalledOnce();
  await act(async () => finish());
  expect(close).toHaveBeenCalledOnce();
});

test.each(["Escape", "focus"])(
  "late success after %s does not close the panel again",
  async (event) => {
    const { finish, close } = pendingOpen(await setup());
    key("Enter");
    if (event === "Escape") key("Escape");
    else fireEvent.focus(window);
    close.mockClear();
    await act(async () => finish());
    expect(close).not.toHaveBeenCalled();
  },
);

test("click and keyboard switches select the first row and focus restores To do", async () => {
  const client = await setup();
  const view = vi.spyOn(client, "setView");
  const todo = screen.getByRole("tab", { name: "To do 7", selected: true });
  const watching = screen.getByRole("tab", { name: "Watching New activity" });
  expect(screen.queryByText("Rotate signing keys")).toBeNull();
  key("Tab");
  button("Replies to your review 1");
  button(/^Validate session tokens /);
  button("Team requests 1");
  expect(selected()?.textContent).toContain("Rotate signing keys");
  expect(screen.queryByText(title)).toBeNull();
  key("Tab", { shiftKey: true });
  expect(selected()?.textContent).toContain(title);
  await userEvent.click(watching);
  expect(selected()?.textContent).toContain("Rotate signing keys");
  await userEvent.click(todo);
  expect(selected()?.textContent).toContain(title);
  key("Tab");
  fireEvent.focus(window);
  expect(todo.getAttribute("aria-selected")).toBe("true");
  expect(selected()?.textContent).toContain(title);
  expect(view).not.toHaveBeenCalled();
});

test("switching tabs keeps the banner button selected", async () => {
  await setup(fixtures.failedSyncs[1]);
  const login = button("Log in again");
  key("ArrowUp");
  key("ArrowUp");
  expect(selected()).toBe(login);
  key("Tab");
  button(/^2 Rotate signing keys /);
  expect(selected()).toBe(login);
  key("Tab");
  button(/^Fix token refresh race /);
  expect(selected()).toBe(login);
});

test("search includes both tabs in order and keeps the current tab", async () => {
  await setup();
  key("Tab");
  fireEvent.click(button("Search"));
  type("retry");
  const hits = screen.getAllByRole("button", { name: /^(3\/3 Wire retry|Update retry)/ });
  expect(hits.map((hit) => hit.textContent)).toEqual([
    "Wire retry into webhook sender",
    "Update retry pipeline",
  ]);
  key("Tab");
  key("Escape");
  screen.getByRole("tab", { selected: true, name: /Watching/ });
});

test("a query with one hit in each tab shows both rows and their total", async () => {
  const client = await setup();
  const tree = structuredClone(fixtures.retry.forYou);
  tree.toDo = [tree.toDo[1]];
  tree.matchCount = 2;
  vi.spyOn(client, "setSearchQuery").mockImplementation(async (query) => {
    client.pushPanelState({ ...fixtures.panel, query, tree });
  });
  fireEvent.click(button("Search"));
  type("retry");
  screen.getByText("2 matches");
  button(/^Bump retry default to 3 /);
  button(/^Update retry pipeline /);
});

test("empty tabs omit the indicators and wait for a successful sync", async () => {
  const client = await setup(fixtures.empty);
  screen.getByRole("tab", { name: "To do" });
  screen.getByRole("tab", { name: "Watching" });
  key("Tab");
  screen.getByText("Nothing to watch right now");
  act(() => client.pushPanelState(fixtures.firstSync));
  expect(screen.queryByText("Nothing to watch right now")).toBeNull();
});

test("search distinguishes repeated headings and shares collapse keys across tabs", async () => {
  const state = structuredClone(fixtures.panel);
  const group = state.tree.watching[0].entries[0];
  if (group.kind !== "group") throw Error("Expected a group");
  group.group.key = group.group.label = "PLA-482";
  const client = await setup(state);
  vi.spyOn(client, "setSearchQuery").mockResolvedValue();
  fireEvent.click(button("Search"));
  const headings = screen.getAllByRole("button", {
    name: /^(Review [23]|[01] of 3 reviewed PLA-482)/,
  });
  expect(headings).toHaveLength(4);
  const ids = new Set<string>();
  for (const heading of headings) {
    fireEvent.pointerMove(heading);
    expect(document.querySelectorAll("[data-selected]")).toHaveLength(1);
    expect(selected()).toBe(heading);
    ids.add(heading.id);
  }
  expect(ids.size).toBe(4);
  key("ArrowUp");
  expect(selected()).toBe(headings[2]);
  fireEvent.click(headings[3]);
  for (const index of [1, 3]) expect(headings[index].getAttribute("aria-expanded")).toBe("false");
  fireEvent.click(headings[2]);
  for (const index of [0, 2]) expect(headings[index].getAttribute("aria-expanded")).toBe("false");
  key("Escape");
  key("Tab");
  fireEvent.pointerMove(button("Review 2"));
  key("ArrowRight");
  fireEvent.pointerMove(button(/PLA-482/));
  key("ArrowRight");
  button(/^2 Rotate signing keys /);
  key("Tab");
  button(/^2\/3 Add retry policy type /);
});

test("pending collapses are independent and arrows act on the last request", async () => {
  const client = await setup();
  const collapse = vi.spyOn(client, "setCollapsed").mockReturnValue(new Promise(() => {}));
  const group = button(/PLA-482/);
  fireEvent.pointerMove(group);
  key("ArrowLeft");
  key("ArrowLeft");
  fireEvent.click(button(/Review 3/));
  key("ArrowRight");
  fireEvent.click(button(/Review 3/));
  expect(collapse.mock.calls.map(([key, value]) => [key.kind, value])).toEqual([
    ["group", true],
    ["section", true],
    ["group", false],
    ["section", false],
  ]);
});

test("failed initial state logs the error and Escape still closes the panel", async () => {
  const client = new MockClient(now);
  const error = new Error("snapshot");
  const log = vi.spyOn(console, "error").mockImplementation(() => {});
  vi.spyOn(client, "panelState").mockRejectedValue(error);
  const close = vi.spyOn(client, "panelClosed");
  await act(async () => {
    mount(client);
  });
  key("Escape");
  expect(close).toHaveBeenCalledOnce();
  expect(log).toHaveBeenCalledWith(error);
});

test.each([{ keyCode: 229 }, { isComposing: true }])(
  "IME keys %j are ignored on both sides of composition",
  async (options) => {
    const client = await setup();
    const open = vi.spyOn(client, "openTarget");
    const search = vi.spyOn(client, "setSearchQuery");
    const close = vi.spyOn(client, "panelClosed");
    const row = selected();
    function checkKeys() {
      for (const name of [
        "Enter",
        "Escape",
        "ArrowUp",
        "ArrowDown",
        "ArrowLeft",
        "ArrowRight",
        "x",
      ]) {
        expect(key(name, options, document.body)).toBe(true);
        expect(selected()).toBe(row);
      }
      expect(open.mock.calls.flat()).toEqual([]);
      expect(search).not.toHaveBeenCalled();
      expect(close).not.toHaveBeenCalled();
    }
    checkKeys();
    fireEvent.compositionStart(input());
    fireEvent.compositionEnd(input());
    search.mockClear();
    checkKeys();
  },
);

test("a restored query opens search with its text", async () => {
  await setup({ ...fixtures.panel, query: "retry", tree: fixtures.retry.forYou });
  expect(input().value).toBe("retry");
  button("Close search");
});

test("arrows move through results while search is open", async () => {
  await setup();
  key("f", { ctrlKey: true });
  type("retry");
  const row = selected();
  key("ArrowUp");
  expect(selected()).toBe(button(/PLA-482/));
  key("ArrowDown");
  expect(selected()).toBe(row);
});

test("window blur ends composition even without compositionend", async () => {
  await setup();
  fireEvent.compositionStart(input());
  fireEvent.blur(window);
  key("ArrowRight");
  key("ArrowRight");
  expect(selected()).toBe(button("acme/api #1412 yours"));
  key("ArrowDown");
  expect(selected()).toBe(button(/mika.*Changes requested/));
});

test("window focus scrolls the list to the top", async () => {
  await setup();
  const viewport = screen.getByText(title).closest('[data-slot="scroll-area-viewport"]');
  if (!viewport) throw new Error("missing viewport");
  viewport.scrollTop = 150;
  fireEvent.focus(window);
  expect(viewport.scrollTop).toBe(0);
});

test("only the latest request settling restores the received heading state", async () => {
  const client = await setup();
  const log = vi.spyOn(console, "error").mockImplementation(() => {});
  const error = new Error("collapse");
  const pending = new Promise<void>(() => {});
  const collapse = vi
    .spyOn(client, "setCollapsed")
    .mockResolvedValue()
    .mockResolvedValueOnce()
    .mockReturnValueOnce(pending)
    .mockRejectedValueOnce(error);
  function toggleHeading() {
    fireEvent.click(button(/Review 3/));
  }
  const external = structuredClone(fixtures.panel);
  for (const section of external.tree.toDo) section.collapsed = true;
  await act(async () => {
    toggleHeading();
    toggleHeading();
    client.pushPanelState(external);
  });
  await act(async () => {
    toggleHeading();
    client.pushPanelState(fixtures.panel);
  });
  expect(log).toHaveBeenCalledWith(error);
  toggleHeading();

  expect(collapse.mock.calls.map(([, value]) => value)).toEqual([true, false, true, true]);
});

const failingTitle = "Handle expired sessions";
function triangle(name: string) {
  return button(`Details of ${name}`);
}
function expanded() {
  return screen.queryAllByRole("button", { name: /^Details of /, expanded: true });
}

test("Right reveals the whole open card, then only the selected detail", async () => {
  await setup();
  key("ArrowRight");
  expect(scroll.mock.contexts.at(-1)).toBe(triangle(title).closest("[data-open]"));
  key("ArrowRight");
  expect(scroll.mock.contexts.at(-1)).toBe(button("acme/api #1412 yours"));
});

test("Down and Up reveal the whole card they open", async () => {
  await setup();
  key("ArrowRight");
  key("ArrowDown");
  expect(scroll.mock.contexts.at(-1)).toBe(triangle(failingTitle).closest("[data-open]"));
  key("ArrowUp");
  expect(scroll.mock.contexts.at(-1)).toBe(triangle(title).closest("[data-open]"));
});

test("Right opens a row, then enters its details, and Left goes back out", async () => {
  await setup();
  const row = selected();
  expect(expanded()).toEqual([]);
  key("ArrowRight");
  expect(expanded()).toEqual([triangle(title)]);
  expect(selected()).toBe(row);
  key("ArrowRight");
  expect(selected()).toBe(button("acme/api #1412 yours"));
  key("ArrowUp");
  expect(selected()).toBe(button("acme/api #1412 yours"));
  key("ArrowDown");
  key("ArrowDown");
  expect(selected()).toBe(button(/^ken Replied/));
  key("ArrowDown");
  expect(selected()).toBe(button(/^ken Replied/));
  key("ArrowLeft");
  expect(selected()).toBe(row);
  key("ArrowLeft");
  expect(expanded()).toEqual([]);
});

test("the open row follows Up and Down until Left", async () => {
  await setup();
  key("ArrowRight");
  key("ArrowDown");
  expect(expanded()).toEqual([triangle(failingTitle)]);
  key("ArrowDown");
  expect(selected()).toBe(button("Review 3"));
  key("ArrowDown");
  expect(selected()).toBe(button(/PLA-482/));
  key("ArrowDown");
  expect(expanded()).toEqual([triangle("Wire retry into webhook sender")]);
  key("ArrowLeft");
  key("ArrowDown");
  expect(expanded()).toEqual([]);
});

test("moving the pointer opens and closes nothing", async () => {
  await setup();
  const pair = [triangle(title), triangle(failingTitle)];
  for (const item of pair) fireEvent.click(item);
  for (const row of screen.getAllByRole("button", { name: /^Details of / })) {
    fireEvent.pointerMove(row);
    expect(expanded()).toEqual(pair);
  }
  fireEvent.click(pair[0]);
  expect(expanded()).toEqual([pair[1]]);
  expect(scroll).not.toHaveBeenCalled();
});

test("the pointer keeps the row the keyboard opened", async () => {
  await setup();
  key("ArrowRight");
  fireEvent.pointerMove(button(/^Handle expired sessions /));
  expect(expanded()).toEqual([triangle(title)]);
  key("ArrowDown");
  expect(expanded()).toEqual([triangle(title)]);
});

test("the active title reports disclosure and Enter opens the row target", async () => {
  const open = vi.spyOn(await setup(), "openTarget");
  const active = document.getElementById(input().getAttribute("aria-activedescendant") ?? "");
  expect(active).toBe(button(/^Fix token refresh race /));
  expect(active?.getAttribute("aria-expanded")).toBe("false");
  key("ArrowRight");
  expect(active?.getAttribute("aria-expanded")).toBe("true");
  key("ArrowLeft");
  expect(active?.getAttribute("aria-expanded")).toBe("false");
  await act(async () => {
    key("Enter");
  });
  expect(open).toHaveBeenCalledExactlyOnceWith(`${url}#pullrequestreview-2201`);
});

test("Enter opens the selected detail", async () => {
  const open = vi.spyOn(await setup(), "openTarget");
  key("ArrowRight");
  key("ArrowRight");
  key("ArrowDown");
  await act(async () => {
    key("Enter");
  });
  expect(open).toHaveBeenCalledExactlyOnceWith(`${url}#pullrequestreview-2201`);
});

test("a new state keeps rows open and the selected detail", async () => {
  const client = await setup();
  key("ArrowRight");
  key("ArrowRight");
  act(() => client.pushPanelState(structuredClone(fixtures.panel)));
  expect(expanded()).toEqual([triangle(title)]);
  expect(selected()).toBe(button("acme/api #1412 yours"));
});

test("losing the selected detail's pull request selects the first row", async () => {
  const client = await setup();
  key("ArrowRight");
  key("ArrowRight");
  expect(selected()).toBe(button("acme/api #1412 yours"));
  const tree = structuredClone(fixtures.trees.byRepository);
  tree.toDo[1].entries.shift();
  tree.toDo[1].count--;
  act(() => client.pushPanelState({ ...fixtures.panel, tree }));
  expect(selected()?.textContent).toContain("Add audit log export");
  key("ArrowDown");
  expect(selected()).toBe(button(/PLA-482/));
});

test("focus closes every row", async () => {
  await setup();
  key("ArrowRight");
  expect(expanded()).toEqual([triangle(title)]);
  fireEvent.focus(window);
  expect(expanded()).toEqual([]);
});

test("search arrows open, enter, leave and close a row at the query boundaries", async () => {
  await setup();
  key("f", { ctrlKey: true });
  type("retry");
  const row = selected();
  input().setSelectionRange(5, 5);
  expect(key("ArrowRight")).toBe(false);
  expect(expanded()).toHaveLength(1);
  expect(selected()).toBe(row);
  expect(key("ArrowRight")).toBe(false);
  expect(selected()).toBe(button("acme/platform #903"));
  expect(key("ArrowRight")).toBe(true);
  expect(key("ArrowLeft")).toBe(true);
  input().setSelectionRange(0, 0);
  expect(key("ArrowLeft")).toBe(false);
  expect(selected()).toBe(row);
  expect(key("ArrowLeft")).toBe(false);
  expect(expanded()).toHaveLength(0);
});

test("search leaves caret movement and text selection to the input", async () => {
  await setup();
  key("f", { ctrlKey: true });
  type("retry");
  for (const arrow of ["ArrowLeft", "ArrowRight"]) {
    input().setSelectionRange(2, 2);
    expect(key(arrow)).toBe(true);
    input().setSelectionRange(0, 5);
    expect(key(arrow)).toBe(true);
    const edge = arrow === "ArrowRight" ? 5 : 0;
    input().setSelectionRange(edge, edge);
    for (const modifier of ["shiftKey", "altKey", "ctrlKey", "metaKey"]) {
      expect(key(arrow, { [modifier]: true })).toBe(true);
    }
  }
  expect(expanded()).toHaveLength(0);
  key("ArrowUp");
  expect(selected()).toBe(button(/PLA-482/));
  expect(key("ArrowRight")).toBe(true);
  input().setSelectionRange(0, 0);
  expect(key("ArrowLeft")).toBe(true);
});

test("Left preserves a manually opened row while search holds it open", async () => {
  const client = await setup();
  fireEvent.click(triangle(title));
  key("f", { ctrlKey: true });
  const tree = structuredClone(fixtures.panel.tree);
  const fix = tree.toDo[0].entries[0];
  if (fix.kind !== "row") throw Error("Expected a row");
  fix.row.detailsMatched = true;
  act(() => client.pushPanelState({ ...fixtures.panel, tree, query: "ken" }));
  input().setSelectionRange(0, 0);
  expect(key("ArrowLeft")).toBe(false);
  act(() => client.pushPanelState({ ...fixtures.panel, query: "fix" }));
  expect(expanded()).toEqual([triangle(title)]);
});

test("search holds a row open while its details match", async () => {
  const client = await setup();
  key("f", { ctrlKey: true });
  function push(query: string, detailsMatched: boolean) {
    const tree = structuredClone(fixtures.panel.tree);
    const fix = tree.toDo[0].entries[0];
    if (fix.kind !== "row") throw Error("Expected a row");
    fix.row.detailsMatched = detailsMatched;
    act(() => client.pushPanelState({ ...fixtures.panel, tree, query }));
  }
  fireEvent.click(triangle(failingTitle));
  push("ken", true);
  expect(expanded()).toEqual([triangle(title), triangle(failingTitle)]);
  fireEvent.click(triangle(title));
  expect(expanded()).toEqual([triangle(title), triangle(failingTitle)]);
  key("ArrowDown");
  expect(selected()).toBe(button("acme/api #1412 yours"));
  push("fix", false);
  expect(expanded()).toEqual([triangle(failingTitle)]);
});

test("search leaves the rows the viewer opened alone", async () => {
  await setup();
  fireEvent.click(triangle(failingTitle));
  key("f", { ctrlKey: true });
  key("ArrowDown");
  key("ArrowDown");
  key("ArrowDown");
  expect(selected()?.textContent).toContain("integration");
  key("Escape");
  expect(expanded()).toEqual([triangle(failingTitle)]);
});

test.each(["Escape", "field", "no match", "blur"])(
  "%s restores rows opened and closed during search",
  async (route) => {
    await setup();
    fireEvent.click(triangle(title));
    key("f", { ctrlKey: true });
    fireEvent.click(triangle(title));
    fireEvent.click(triangle(failingTitle));
    type("retry");
    type("");
    expect(expanded()).toEqual([triangle(failingTitle)]);
    if (route === "field") fireEvent.click(button("Close search"));
    else if (route === "no match") {
      type("x");
      fireEvent.click(screen.getAllByRole("button", { name: "Close search" })[1]);
    } else if (route === "blur") fireEvent.blur(window);
    else key("Escape");
    expect(expanded()).toEqual([triangle(title)]);
    fireEvent.focus(window);
    expect(expanded()).toEqual([]);
  },
);

test("closing search selects the second row when its selected detail disappears", async () => {
  await setup();
  key("ArrowDown");
  const second = selected();
  key("f", { ctrlKey: true });
  key("ArrowRight");
  key("ArrowRight");
  expect(selected()).not.toBe(second);
  key("Escape");
  expect(selected()).toBe(second);
});

test("closing search resumes opening rows across headings", async () => {
  await setup();
  key("ArrowRight");
  key("ArrowDown");
  key("ArrowDown");
  key("f", { ctrlKey: true });
  key("ArrowDown");
  key("Escape");
  expect(selected()).toBe(button(/PLA-482/));
  key("ArrowDown");
  expect(expanded()).toEqual([triangle("Wire retry into webhook sender")]);
});

test("the panel applies the dark appearance from a state push", async () => {
  const client = await setup();
  await act(async () =>
    client.pushPanelState({
      ...fixtures.panel,
      darkAppearance: { background: 0, text: 50 },
    }),
  );
  expect(document.documentElement.style.getPropertyValue("--dark-background")).toBe("#000000");
});
