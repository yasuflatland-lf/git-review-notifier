import { act, fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { createTranslator, type MessageKey } from "@/i18n";
import { opsSource, plaSource } from "@/ipc/fixtures";
import type { PatternPreviewDto } from "@/ipc/generated/PatternPreviewDto";
import { IpcProvider } from "@/ipc/IpcProvider";
import { MockClient } from "@/ipc/mockClient";
import { Settings } from "../Settings";

const t = createTranslator("en");
const plaHeading = "3 pull requests group under PLA-482";
const opsHeading = "2 pull requests group under OPS-17";
const button = (name: string) => screen.getByRole("button", { name });
const input = () => screen.getByRole<HTMLInputElement>("textbox");
const deletes = () => screen.getAllByRole("button", { name: t("settings.grouping.delete") });
const press = (key: "add" | "confirm_new" | "save" | "cancel") =>
  userEvent.click(button(t(`settings.grouping.${key}`)));
const disabled = (key: "confirm_new" | "save" | "cancel") =>
  (button(t(`settings.grouping.${key}`)) as HTMLButtonElement).disabled;
const dimmed = (heading: string) =>
  screen.getByText(heading).closest("[data-dimmed]")?.getAttribute("data-dimmed");
const change = (value: string) =>
  act(async () => {
    fireEvent.change(input(), { target: { value } });
  });

function pendingPreview() {
  let resolve!: (value: PatternPreviewDto) => void;
  const promise = new Promise<PatternPreviewDto>((done) => {
    resolve = done;
  });
  return { promise, resolve };
}

async function mount() {
  const client = new MockClient();
  const subscribe = vi.spyOn(client, "onSettingsState");
  const save = vi.spyOn(client, "savePatterns");
  const preview = vi.spyOn(client, "previewPattern");
  render(
    <IpcProvider client={client}>
      <Settings />
    </IpcProvider>,
  );
  await screen.findByText(plaHeading);
  const savedSources = () => save.mock.lastCall?.[0].map((rule) => rule.source);
  return { client, save, savedSources, preview, push: subscribe.mock.calls[0][0] };
}

test("the page has a section for the patterns, the selected pattern and the result", async () => {
  await mount();
  const region = (key: MessageKey) => within(screen.getByRole("region", { name: t(key) }));
  const patterns = region("settings.grouping.patterns");
  patterns.getByText(t("settings.grouping.description"));
  patterns.getByRole("button", { name: t("settings.grouping.add") });
  const selected = region("settings.grouping.selected");
  selected.getByText(t("settings.grouping.format"));
  selected.getByText(t("settings.grouping.hint"));
  selected.getByRole("textbox");
  selected.getByRole("button", { name: t("settings.grouping.save") });
  region("settings.grouping.preview").getByText(plaHeading);
});

test("a new pattern renames its section", async () => {
  await mount();
  await press("add");
  screen.getByRole("region", { name: t("settings.grouping.new") });
  expect(screen.queryByRole("region", { name: t("settings.grouping.selected") })).toBeNull();
});

test("the first pattern previews on mount and selecting a source shows its rows", async () => {
  const { client, preview } = await mount();
  const open = vi.spyOn(client, "openTarget");
  expect(preview).toHaveBeenCalledWith(plaSource);
  screen.getByText(t("settings.grouping.description"));
  screen.getByText(t("settings.grouping.hint"));
  expect(screen.getByText("PLA-482 3/3").tagName).toBe("MARK");
  fireEvent.click(screen.getByText("PLA-482 3/3"));
  expect(open.mock.calls.flat()).toEqual(["https://github.com/acme/platform/pull/903"]);
  await userEvent.click(button(opsSource));
  expect(input().value).toBe(opsSource);
  screen.getByText(opsHeading);
  screen.getByText(t("settings.grouping.unmatched", { count: 10 }));
});

test.each([
  ["PLA-", "pattern.missing_id"],
  ["PLA-{id}{id}", "pattern.duplicate_slot"],
  ["PLA-{id} {total}", "pattern.total_without_n"],
  ["{id}", "pattern.nothing_before_id"],
  ["PLA-{id} {x}", "pattern.unknown_slot"],
] as const)(
  "a rejected %s dims the previous result and cannot enter a save",
  async (draft, key) => {
    const { save } = await mount();
    await change(draft);
    screen.getByRole("textbox", { description: t(key) });
    expect(dimmed(plaHeading)).toBe("true");
    expect(save).not.toHaveBeenCalled();
    expect(disabled("save")).toBe(true);
    await userEvent.click(screen.getByRole("switch", { name: plaSource }));
    expect(save.mock.lastCall?.[0][0]).toMatchObject({ source: plaSource, enabled: false });
    expect(input().value).toBe(draft);
  },
);

test("Alt and arrows move the focused row with selection and focus intact", async () => {
  const { client } = await mount();
  const user = userEvent.setup();
  const target = button(opsSource);
  target.focus();
  await user.keyboard("{Alt>}{ArrowUp}{/Alt}");
  expect(screen.getAllByRole("group")[0].getAttribute("aria-current")).toBe("true");
  expect(document.activeElement).toBe(target);
  expect(input().value).toBe(opsSource);
  expect((await client.settingsState()).patterns[0].source).toBe(opsSource);
  await user.keyboard("{Alt>}{ArrowDown}{/Alt}");
  expect(document.activeElement).toBe(target);
  expect((await client.settingsState()).patterns[0].source).toBe(plaSource);
});

test.each(["pointerUp", "pointerCancel"] as const)(
  "drag follows the pointer until %s outside the list",
  async (end) => {
    const { save, savedSources } = await mount();
    const handle = screen.getAllByRole("button", { name: t("settings.grouping.drag") })[0];
    fireEvent.pointerDown(handle, { button: 0, pointerId: 5 });
    fireEvent.pointerMove(button(opsSource), { pointerId: 5 });
    expect(savedSources()).toEqual([opsSource, plaSource]);
    fireEvent[end](document.body, { pointerId: 5 });
    expect(document.activeElement).toBe(button(plaSource));
    fireEvent.pointerMove(button(opsSource), { pointerId: 5 });
    expect(save).toHaveBeenCalledOnce();
  },
);

test("delete saves immediately and undo restores position, selection and focus", async () => {
  const { savedSources } = await mount();
  const user = userEvent.setup();
  await user.click(deletes()[0]);
  expect(savedSources()).toEqual([opsSource]);
  expect(document.activeElement).toBe(button(opsSource));
  await user.click(button(t("settings.grouping.undo")));
  expect(savedSources()).toEqual([plaSource, opsSource]);
  expect(document.activeElement).toBe(button(plaSource));
  expect(input().value).toBe(plaSource);
  expect(screen.queryByText(t("settings.grouping.deleted"))).toBeNull();
});

test("each deletion restarts five seconds of undo, including the last row", async () => {
  const { save } = await mount();
  vi.useFakeTimers();
  try {
    await act(async () => {
      fireEvent.click(deletes()[0]);
    });
    act(() => vi.advanceTimersByTime(4000));
    fireEvent.click(deletes()[0]);
    expect(document.activeElement).toBe(button(t("settings.grouping.add")));
    expect(save.mock.lastCall?.[0]).toEqual([]);
    screen.getByText(t("settings.grouping.empty"));
    expect(screen.queryByRole("textbox")).toBeNull();
    expect(screen.queryByText(t("settings.grouping.preview"))).toBeNull();
    act(() => vi.advanceTimersByTime(4999));
    screen.getByText(t("settings.grouping.deleted"));
    button(t("settings.grouping.undo")).focus();
    act(() => vi.advanceTimersByTime(1));
    expect(document.activeElement).toBe(button(t("settings.grouping.add")));
    expect(screen.queryByText(t("settings.grouping.deleted"))).toBeNull();
    await act(async () => {
      fireEvent.click(button(t("settings.grouping.add")));
    });
    expect(document.activeElement).toBe(input());
    expect(screen.queryByRole("switch")).toBeNull();
    expect(save).toHaveBeenCalledTimes(2);
  } finally {
    vi.useRealTimers();
  }
});

test("a pending keystroke keeps the rejection and chips only on the same row", async () => {
  const { client, preview } = await mount();
  await change("PLA-{id} {total}");
  const edit = pendingPreview();
  preview.mockReturnValueOnce(edit.promise);
  await change("PLA-{id} {total} ");
  screen.getByRole("textbox", { description: t("pattern.total_without_n") });
  expect(dimmed(plaHeading)).toBe("true");
  screen.getByText("{total}");

  const selection = pendingPreview();
  preview.mockReturnValueOnce(selection.promise);
  await userEvent.click(button(opsSource));
  expect(input().getAttribute("aria-invalid")).toBe("false");
  expect(screen.queryByText("{id}")).toBeNull();
  await act(async () => edit.resolve(await client.previewPattern("PLA-{id} {total}")));
  expect(screen.queryByText(t("pattern.total_without_n"))).toBeNull();
  await act(async () => selection.resolve(await client.previewPattern(opsSource)));
  screen.getByText(opsHeading);
});

test("a late valid preview cannot accept a newer rejection or replace the result", async () => {
  const { client, preview, save } = await mount();
  const old = pendingPreview();
  preview.mockReturnValueOnce(old.promise);
  await change(opsSource);
  await change("PLA-");
  await act(async () => old.resolve(await client.previewPattern(opsSource)));
  screen.getByText(t("pattern.missing_id"));
  screen.getByText(plaHeading);
  expect(disabled("save")).toBe(true);
  expect(save).not.toHaveBeenCalled();
});

test("reports IPC failures", async () => {
  const { preview, save } = await mount();
  const error = vi.spyOn(console, "error").mockImplementation(() => {});
  try {
    preview.mockRejectedValueOnce({ kind: "systemFailed" });
    await change("NEW-{id}");
    expect(error).toHaveBeenCalledTimes(1);
    expect(disabled("save")).toBe(true);
    save.mockRejectedValueOnce({ kind: "systemFailed" });
    await userEvent.click(screen.getByRole("switch", { name: opsSource }));
    expect(error).toHaveBeenCalledTimes(2);
    expect(error).toHaveBeenLastCalledWith({ kind: "systemFailed" });
    expect(screen.queryByRole("alert")).toBeNull();
  } finally {
    error.mockRestore();
  }
});

test.each([{ login: "other" }, { host: "enterprise.example" }])(
  "changing account %o replaces rows and cancels the previous edit",
  async (account) => {
    const { client, preview, save, push } = await mount();
    const state = await client.settingsState();
    const pending = pendingPreview();
    preview.mockReturnValueOnce(pending.promise);
    await change("NEW-{id}");
    await act(async () =>
      push({ ...state, account: { ...state.account, ...account }, patterns: [state.patterns[1]] }),
    );
    await act(async () => pending.resolve(await client.previewPattern("NEW-{id}")));
    expect(save).not.toHaveBeenCalled();
    expect(input().value).toBe(opsSource);
    expect(deletes()).toHaveLength(1);
    await userEvent.click(screen.getByRole("switch"));
    expect(save.mock.lastCall?.[0]).toEqual([{ ...state.patterns[1], enabled: false }]);
  },
);

async function reopen() {
  await userEvent.click(button(t("settings.page.bots")));
  await userEvent.click(button(t("settings.page.grouping")));
}

test("reopening selects and previews the first row", async () => {
  await mount();
  await userEvent.click(button(opsSource));
  await reopen();
  expect(input().value).toBe(plaSource);
  screen.getByText(plaHeading);
});

test("leaving Grouping discards undo", async () => {
  await mount();
  await userEvent.click(deletes()[1]);
  button(t("settings.grouping.undo"));
  await reopen();
  expect(screen.queryByText(t("settings.grouping.undo"))).toBeNull();
});

test.each(["name", "handle"])(
  "clicking the %s focuses it for keyboard reordering",
  async (part) => {
    const { savedSources } = await mount();
    const target =
      part === "name"
        ? button(opsSource)
        : screen.getAllByRole("button", { name: t("settings.grouping.drag") })[1];
    fireEvent.click(target);
    expect(document.activeElement).toBe(target);
    await userEvent.keyboard("{Alt>}{ArrowUp}{/Alt}");
    expect(savedSources()).toEqual([opsSource, plaSource]);
  },
);

test("a settings push refreshes results and a save push does not save again", async () => {
  const { client, preview, save } = await mount();
  preview.mockResolvedValueOnce({
    slots: [],
    outcome: { kind: "result", groups: [], unmatched: 42 },
  });
  await act(() => client.setLaunchAtLogin(false));
  screen.getByText(t("settings.grouping.unmatched", { count: 42 }));
  expect(screen.queryByText(plaHeading)).toBeNull();
  expect(save).not.toHaveBeenCalled();
  preview.mockClear();
  await change("NEW-{id}");
  await press("save");
  expect(preview.mock.calls).toEqual([["NEW-{id}"], ["NEW-{id}"]]);
  expect(save).toHaveBeenCalledOnce();
});

test("adding after deleting all rows starts with an empty result", async () => {
  await mount();
  await userEvent.click(deletes()[1]);
  await userEvent.click(deletes()[0]);
  await userEvent.click(button(t("settings.grouping.add")));
  expect(screen.queryByText(t("pattern.missing_id"))).toBeNull();
  expect(document.querySelector("[data-dimmed]")).toBeNull();
});

test("a pending edit hides chips whose text shifted", async () => {
  const { preview } = await mount();
  screen.getByText("{id}");
  preview.mockReturnValueOnce(pendingPreview().promise);
  await change(`x${plaSource}`);
  expect(screen.queryByText("{id}")).toBeNull();
  // A stale range would cover this shifted text.
  expect(screen.queryByText("-{id")).toBeNull();
});

test("deleting the selected last row selects and focuses the previous row", async () => {
  await mount();
  await userEvent.click(button(opsSource));
  await userEvent.click(deletes()[1]);
  expect(screen.getByRole("group", { name: plaSource }).getAttribute("aria-current")).toBe("true");
  expect(input().value).toBe(plaSource);
  expect(document.activeElement).toBe(button(plaSource));
});

test("typing saves nothing and Save stores the text and says so until the next edit", async () => {
  const { save, savedSources } = await mount();
  expect(disabled("save")).toBe(true);
  expect(disabled("cancel")).toBe(true);
  await change("NEW-{id}");
  expect(save).not.toHaveBeenCalled();
  button(plaSource);
  await press("save");
  expect(savedSources()).toEqual(["NEW-{id}", opsSource]);
  button("NEW-{id}");
  screen.getByText(t("settings.grouping.saved"));
  expect(disabled("save")).toBe(true);
  expect(document.activeElement).toBe(input());
  await change("NEW-{id} {n}");
  expect(screen.queryByText(t("settings.grouping.saved"))).toBeNull();
});

test("a new pattern joins the list only when added", async () => {
  const { save, savedSources } = await mount();
  await press("add");
  expect(document.activeElement).toBe(
    screen.getByRole("textbox", { name: t("settings.grouping.new") }),
  );
  expect(screen.getAllByRole("switch")).toHaveLength(2);
  expect(input().getAttribute("aria-invalid")).toBe("false");
  expect(screen.queryByText(t("settings.grouping.preview"))).toBeNull();
  expect(disabled("confirm_new")).toBe(true);
  await userEvent.keyboard("{Enter}");
  await change("   ");
  expect(disabled("confirm_new")).toBe(true);
  await userEvent.keyboard("{Enter}");
  expect(save).not.toHaveBeenCalled();
  await change("NEW-{id}");
  await userEvent.keyboard("{Enter}");
  expect(savedSources()).toEqual([plaSource, opsSource, "NEW-{id}"]);
  screen.getByRole("switch", { name: "NEW-{id}", checked: true });
  expect(screen.getByRole("group", { name: "NEW-{id}" }).getAttribute("aria-current")).toBe("true");
  screen.getByText(t("settings.grouping.added"));
});

test("an existing pattern cannot be emptied, and Cancel restores it", async () => {
  const { save } = await mount();
  await change("");
  screen.getByText(t("pattern.missing_id"));
  expect(disabled("save")).toBe(true);
  button(plaSource);
  await press("cancel");
  expect(input().value).toBe(plaSource);
  expect(dimmed(plaHeading)).toBe("false");
  expect(save).not.toHaveBeenCalled();
});

test("Cancel on a new pattern returns to the previous one, or to the empty list", async () => {
  await mount();
  await userEvent.click(button(opsSource));
  await press("add");
  await press("cancel");
  expect(input().value).toBe(opsSource);
  await userEvent.click(deletes()[1]);
  await userEvent.click(deletes()[0]);
  await press("add");
  await press("cancel");
  expect(screen.queryByRole("textbox")).toBeNull();
  expect(document.activeElement).toBe(button(t("settings.grouping.add")));
});

test.each([
  { kind: "rejected", index: 0, error: { kind: "missingId" } },
  { kind: "notSaved" },
  { kind: "systemFailed" },
])("a failed confirmation %o keeps the text and says so until the next save", async (reason) => {
  const { save } = await mount();
  const error = vi.spyOn(console, "error").mockImplementation(() => {});
  try {
    save.mockRejectedValueOnce(reason);
    await change("NEW-{id}");
    await press("save");
    expect(screen.getByRole("alert").textContent).toBe(t("settings.grouping.save_failed"));
    expect(input().value).toBe("NEW-{id}");
    button(plaSource);
    expect(screen.queryByText(t("settings.grouping.saved"))).toBeNull();
    await press("save");
    expect(screen.queryByRole("alert")).toBeNull();
    screen.getByText(t("settings.grouping.saved"));
    expect(error).toHaveBeenCalledTimes(reason.kind === "systemFailed" ? 1 : 0);
  } finally {
    error.mockRestore();
  }
});

test("Enter twice adds one pattern, and a switch changed meanwhile is kept", async () => {
  const { client, save } = await mount();
  await press("add");
  await change("NEW-{id}");
  const finish = pendingSave(save);
  fireEvent.keyDown(input(), { key: "Enter" });
  fireEvent.keyDown(input(), { key: "Enter" });
  expect(save).toHaveBeenCalledOnce();
  fireEvent.click(screen.getByRole("switch", { name: opsSource }));
  await finish();
  expect((await client.settingsState()).patterns).toMatchObject([
    { source: plaSource, enabled: true },
    { source: opsSource, enabled: false },
    { source: "NEW-{id}", enabled: true },
  ]);
  expect(screen.getAllByRole("switch")).toHaveLength(3);
});

test("the draft survives a settings push and changes to other rows", async () => {
  const { client, savedSources } = await mount();
  await change("NEW-{id}");
  await act(() => client.setLaunchAtLogin(false));
  await userEvent.click(button(plaSource));
  await userEvent.click(screen.getByRole("switch", { name: plaSource }));
  expect(savedSources()).toEqual([plaSource, opsSource]);
  await userEvent.click(deletes()[1]);
  expect(input().value).toBe("NEW-{id}");
  await press("add");
  await change("OTHER-{id}");
  await press("add");
  expect(input().value).toBe("OTHER-{id}");
});

test("selecting another pattern or leaving the page discards the draft", async () => {
  const { save } = await mount();
  await change("NEW-{id}");
  await userEvent.click(button(opsSource));
  await userEvent.click(button(plaSource));
  expect(input().value).toBe(plaSource);
  await change("NEW-{id}");
  await reopen();
  expect(input().value).toBe(plaSource);
  expect(save).not.toHaveBeenCalled();
});

test("a switch whose save fails says so", async () => {
  const { save } = await mount();
  save.mockRejectedValueOnce({ kind: "notSaved" });
  await userEvent.click(screen.getByRole("switch", { name: opsSource }));
  expect(screen.getByRole("alert").textContent).toBe(t("settings.grouping.save_failed"));
});

function pendingSave(save: Awaited<ReturnType<typeof mount>>["save"]) {
  let finish!: () => void;
  save.mockReturnValueOnce(
    new Promise<void>((done) => {
      finish = done;
    }),
  );
  return () => act(async () => finish());
}

test.each(["another pattern", "another page"])(
  "the field shows the saved text after a visit to %s during the save",
  async (place) => {
    const { save } = await mount();
    const finish = pendingSave(save);
    await change("NEW-{id}");
    await press("save");
    if (place === "another page") await reopen();
    else {
      await userEvent.click(button(opsSource));
      await userEvent.click(button(plaSource));
    }
    await finish();
    button("NEW-{id}");
    expect(input().value).toBe("NEW-{id}");
    expect(disabled("save")).toBe(true);
  },
);

test("an account change during a save never saves the old patterns again", async () => {
  const { client, save, push } = await mount();
  const state = await client.settingsState();
  const finish = pendingSave(save);
  await change("NEW-{id}");
  await press("save");
  await userEvent.click(screen.getByRole("switch", { name: opsSource }));
  await act(async () => push({ ...state, account: { ...state.account, login: "other" } }));
  save.mockClear();
  await finish();
  expect(save).not.toHaveBeenCalled();
});
