import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent, { type UserEvent } from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { createTranslator } from "@/i18n";
import type { RepositoryListDto } from "@/ipc/generated/RepositoryListDto";
import { IpcProvider } from "@/ipc/IpcProvider";
import { MockClient } from "@/ipc/mockClient";
import { Settings } from "../Settings";

const t = createTranslator("en");
const search = () => screen.getByRole("button", { name: t("settings.muted.search.button") });
const input = () =>
  screen.getByRole<HTMLInputElement>("textbox", { name: t("settings.muted.search.placeholder") });
const matches = (count: number) => t("settings.muted.search.matches", { count });
const switchName = (repository: string) => `${t("settings.muted.switch")} ${repository}`;

async function mount(client = new MockClient()) {
  const user = userEvent.setup();
  render(
    <IpcProvider client={client}>
      <Settings initialPage="muted" />
    </IpcProvider>,
  );
  await screen.findByRole("heading", { name: t("settings.page.muted") });
  return user;
}

test("opening search in the title row preserves the title and repository rows", async () => {
  const user = await mount();
  const title = screen.getByRole("heading", { level: 2 });
  const rows = await screen.findAllByRole("switch");
  expect(rows).toHaveLength(4);
  screen.getByRole("switch", {
    name: switchName("acme/api"),
    checked: false,
    description: t("settings.muted.open", { count: 5 }),
  });
  screen.getByRole("switch", {
    name: switchName("acme/legacy-billing"),
    checked: true,
    description: t("settings.muted.no_open"),
  });
  await user.click(search());
  expect(document.activeElement).toBe(input());
  expect(input().closest("header")).toBe(title.closest("header"));
  expect(screen.getByRole("heading", { level: 2 })).toBe(title);
  const after = screen.getAllByRole("switch");
  expect(after).toHaveLength(rows.length);
  for (const [index, row] of rows.entries()) expect(after[index]).toBe(row);
});

test("the section keeps its heading and note when no repository matches", async () => {
  const user = await mount();
  await screen.findAllByRole("switch");
  await user.keyboard("missing");
  await screen.findByText(t("settings.muted.no_match", { query: "missing" }));
  const section = within(screen.getByRole("region", { name: t("settings.muted.repositories") }));
  section.getByText(t("settings.muted.description"));
  await user.click(section.getByText(t("settings.muted.search.close")));
  expect(await screen.findAllByRole("switch")).toHaveLength(4);
});

test.each(["ctrlKey", "metaKey"])(
  "%s with F opens search and refocuses it without clearing",
  async (modifier) => {
    const user = await mount();
    const find = () => fireEvent.keyDown(window, { key: "f", [modifier]: true });
    expect(find()).toBe(false);
    expect(document.activeElement).toBe(input());
    await user.keyboard("api");
    await screen.findByText(matches(1));
    screen.getByRole("switch").focus();
    expect(find()).toBe(false);
    expect(document.activeElement).toBe(input());
    expect(input().value).toBe("api");
  },
);

test("typing supplies the first character once and shows the returned count and highlight", async () => {
  const user = await mount();
  await user.keyboard("a");
  expect(input().value).toBe("a");
  await user.keyboard("pi");
  expect(input().value).toBe("api");
  await screen.findByText(matches(1));
  expect(screen.getByText("api").tagName).toBe("MARK");
});

test("closed search ignores Escape, editing, composition, modifiers, space and handled keys", async () => {
  await mount();
  expect(fireEvent.keyDown(window, { key: "Escape" })).toBe(true);
  for (const event of [
    { key: " " },
    { key: "a", ctrlKey: true },
    { key: "a", metaKey: true },
    { key: "a", altKey: true },
    { key: "a", isComposing: true },
    { key: "a", keyCode: 229 },
  ]) {
    expect(fireEvent.keyDown(window, event)).toBe(true);
  }
  const event = new KeyboardEvent("keydown", { key: "a", cancelable: true });
  event.preventDefault();
  fireEvent(window, event);
  for (const tag of ["input", "textarea", "select", "div"]) {
    const target = document.createElement(tag);
    if (tag === "div") target.setAttribute("contenteditable", "true");
    document.body.append(target);
    expect(fireEvent.keyDown(target, { key: "a" })).toBe(true);
    target.remove();
  }
  expect(screen.queryByRole("textbox")).toBeNull();
});

test.each([
  {
    name: "Escape",
    query: "api",
    count: 1,
    close: (user: UserEvent) => user.keyboard("{Escape}"),
  },
  {
    name: "close button",
    query: "api",
    count: 1,
    close: (user: UserEvent) =>
      user.click(screen.getByRole("button", { name: t("settings.muted.search.close") })),
  },
  {
    name: "Escape on switch",
    query: "api",
    count: 1,
    close: async (user: UserEvent) => {
      screen.getByRole("switch").focus();
      await user.keyboard("{Escape}");
    },
  },
  {
    name: "Close search",
    query: "missing",
    count: 0,
    close: async (user: UserEvent) => {
      screen.getByText(t("settings.muted.no_match", { query: "missing" }));
      await user.click(screen.getByText(t("settings.muted.search.close")));
    },
  },
])("$name clears the query and restores the list", async ({ query, count, close }) => {
  const user = await mount();
  await user.click(search());
  await user.keyboard(query);
  await screen.findByText(matches(count));
  await close(user);
  expect(screen.queryByRole("textbox")).toBeNull();
  await waitFor(() => expect(screen.getAllByRole("switch")).toHaveLength(4));
  await user.click(search());
  expect(input().value).toBe("");
});

test("clicking a match reads the same query again and keeps focus in search", async () => {
  const client = new MockClient();
  const read = vi.spyOn(client, "repositories");
  const user = await mount(client);
  await user.keyboard("api");
  await screen.findByText(matches(1));
  const row = screen.getByRole("switch", { checked: false });
  read.mockClear();
  await user.click(row);
  expect(await screen.findByRole("switch", { checked: true })).toBe(row);
  expect(read).toHaveBeenCalledExactlyOnceWith("api");
  expect(document.activeElement).toBe(input());
  await user.keyboard("x");
  expect(input().value).toBe("apix");
});

test("Space toggles a match and keeps focus on its switch", async () => {
  const user = await mount();
  await user.keyboard("api");
  await screen.findByText(matches(1));
  const row = screen.getByRole("switch", { checked: false });
  row.focus();
  await user.keyboard(" ");
  expect(await screen.findByRole("switch", { checked: true })).toBe(row);
  expect(document.activeElement).toBe(row);
  expect(input().value).toBe("api");
});

test("unmuting acme/web updates its switch in the full list", async () => {
  const client = new MockClient();
  const write = vi.spyOn(client, "setRepositoryMuted");
  const user = await mount(client);
  const name = switchName("acme/web");
  await user.click(await screen.findByRole("switch", { name, checked: true }));
  expect(write).toHaveBeenCalledExactlyOnceWith({ owner: "acme", name: "web" }, false);
  await screen.findByRole("switch", { name, checked: false });
});

function delayNextWrite(client: MockClient) {
  let resolve!: () => void;
  vi.spyOn(client, "setRepositoryMuted").mockReturnValueOnce(
    new Promise<void>((done) => {
      resolve = done;
    }),
  );
  return resolve;
}

test("the list refreshes once after the mute write finishes", async () => {
  const client = new MockClient();
  const read = vi.spyOn(client, "repositories");
  const resolve = delayNextWrite(client);
  const user = await mount(client);
  const row = await screen.findByRole("switch", { name: switchName("acme/api") });
  read.mockClear();
  await user.click(row);
  expect(read).not.toHaveBeenCalled();
  await act(() => resolve());
  expect(read).toHaveBeenCalledExactlyOnceWith("");
});

test("Escape during a mute write keeps search closed and refreshes the full list", async () => {
  const client = new MockClient();
  const read = vi.spyOn(client, "repositories");
  const resolve = delayNextWrite(client);
  const user = await mount(client);
  await user.keyboard("api");
  await screen.findByText(matches(1));
  await user.click(screen.getByRole("switch"));
  await user.keyboard("{Escape}");
  expect(screen.queryByRole("textbox")).toBeNull();
  read.mockClear();
  await act(() => resolve());
  expect(screen.queryByRole("textbox")).toBeNull();
  expect(read).toHaveBeenLastCalledWith("");
});

test("leaving Muted removes the shortcut and discards the query", async () => {
  const user = await mount();
  await user.keyboard("api");
  await screen.findByText(matches(1));
  await user.click(screen.getByRole("button", { name: t("settings.page.bots") }));
  expect(fireEvent.keyDown(window, { key: "f", ctrlKey: true })).toBe(true);
  await user.click(screen.getByRole("button", { name: t("settings.page.muted") }));
  await waitFor(() => expect(screen.getAllByRole("switch")).toHaveLength(4));
  await user.click(search());
  expect(input().value).toBe("");
});

function delayNextRead(client: MockClient) {
  let resolve!: (list: RepositoryListDto) => void;
  vi.spyOn(client, "repositories").mockReturnValueOnce(
    new Promise((done) => {
      resolve = done;
    }),
  );
  return resolve;
}

test("a new query does not inherit the previous no-match message", async () => {
  const client = new MockClient();
  const user = await mount(client);
  await user.keyboard("ap");
  await screen.findByText(t("settings.muted.no_match", { query: "ap" }));
  const resolve = delayNextRead(client);
  await user.keyboard("i");
  expect(screen.queryByText(t("settings.muted.no_match", { query: "api" }))).toBeNull();
  expect(screen.queryByText(matches(0))).toBeNull();
  const answer = await client.repositories("api");
  await act(() => resolve(answer));
  await screen.findByText(matches(1));
});

test("an empty repository list appears only after the initial answer", async () => {
  const client = new MockClient();
  const resolve = delayNextRead(client);
  await mount(client);
  expect(screen.queryByText(t("settings.muted.empty"))).toBeNull();
  await act(() => resolve({ entries: [] }));
  await screen.findByText(t("settings.muted.empty"));
  expect(screen.queryByRole("switch")).toBeNull();
});

test("a whitespace-only query with no repositories shows the empty list message", async () => {
  const user = await mount();
  await user.click(search());
  await user.keyboard("   ");
  await screen.findByText(t("settings.muted.empty"));
});

test("pending queries keep rows without stale counts and late answers are ignored", async () => {
  const client = new MockClient();
  const user = await mount(client);
  await user.keyboard("api");
  await screen.findByText(matches(1));
  const row = screen.getByRole("switch");
  const resolve = delayNextRead(client);
  await user.keyboard("x");
  expect(screen.getByRole("switch")).toBe(row);
  expect(screen.queryByText(matches(1))).toBeNull();
  const answer = await client.repositories("api");
  const resolveCurrent = delayNextRead(client);
  await user.keyboard("{Backspace}");
  await act(() => resolveCurrent(answer));
  await act(() => resolve({ entries: [] }));
  expect(screen.getByRole("switch")).toBe(row);
  await screen.findByText(matches(1));
});
