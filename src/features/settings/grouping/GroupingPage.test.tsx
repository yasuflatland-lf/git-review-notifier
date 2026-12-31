import { act, fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { createTranslator } from "@/i18n";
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

test("a refused save says so until the next save", async () => {
  const { client, save } = await mount();
  const original = (await client.settingsState()).patterns;
  save.mockRejectedValueOnce({ kind: "rejected", index: 0, error: { kind: "missingId" } });
  await change("ABC-{id}");
  expect(screen.getByRole("alert").textContent).toBe(t("settings.grouping.save_failed"));
  expect((await client.settingsState()).patterns).toEqual(original);
  await change("XYZ-{id}");
  expect((await client.settingsState()).patterns[0].source).toBe("XYZ-{id}");
  expect(screen.queryByRole("alert")).toBeNull();
});

test("adding focuses an enabled blank row and each keystroke previews the draft", async () => {
  const { save, savedSources, preview } = await mount();
  const user = userEvent.setup();
  await user.click(button(t("settings.grouping.add")));
  expect(document.activeElement).toBe(input());
  expect(input().value).toBe("");
  screen.getByRole("switch", { name: t("settings.grouping.blank"), checked: true });
  screen.getByText(t("pattern.missing_id"));
  expect(save).not.toHaveBeenCalled();
  await change("OPS-{id} part {");
  expect(preview).toHaveBeenLastCalledWith("OPS-{id} part {");
  await user.keyboard("n");
  expect(preview).toHaveBeenLastCalledWith("OPS-{id} part {n");
  await user.keyboard("}");
  expect(preview).toHaveBeenLastCalledWith(opsSource);
  screen.getByText(opsHeading);
  expect(savedSources()).toEqual([plaSource, opsSource, opsSource]);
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
    await userEvent.click(screen.getByRole("switch", { name: draft }));
    expect(save.mock.lastCall?.[0][0]).toMatchObject({ source: plaSource, enabled: false });
    await userEvent.click(button(opsSource));
    expect(dimmed(opsHeading)).toBe("false");
    await userEvent.click(button(draft));
    expect(input().value).toBe(draft);
    await change("ABC-{id}");
    expect(save.mock.lastCall?.[0][0].source).toBe("ABC-{id}");
    for (const [patterns] of save.mock.calls)
      expect(patterns.map((rule) => rule.source)).not.toContain(draft);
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
  expect(screen.queryByRole("status")).toBeNull();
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
    expect(screen.queryByRole("status")).toBeNull();
    await act(async () => {
      fireEvent.click(button(t("settings.grouping.add")));
    });
    expect(document.activeElement).toBe(input());
    fireEvent.click(screen.getByRole("switch"));
    expect(save.mock.lastCall?.[0]).toEqual([]);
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
  expect(save).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole("switch", { name: opsSource }));
  expect(save.mock.lastCall?.[0][0].source).toBe(plaSource);
});

test("a pending edit saves in the new order without taking over another row's preview", async () => {
  const { client, preview, savedSources } = await mount();
  const pending = pendingPreview();
  preview.mockReturnValueOnce(pending.promise);
  await change("NEW-{id}");
  button(opsSource).focus();
  await userEvent.keyboard("{Alt>}{ArrowUp}{/Alt}");
  expect(savedSources()).toEqual([opsSource, plaSource]);
  await act(async () => pending.resolve(await client.previewPattern("NEW-{id}")));
  expect(savedSources()).toEqual([opsSource, "NEW-{id}"]);
  screen.getByText(opsHeading);
});

test("a pending edit saves on another page with the latest switches", async () => {
  const { client, preview, save } = await mount();
  const accepted = await client.previewPattern("NEW-{id}");
  const pending = pendingPreview();
  preview.mockReturnValue(pending.promise);
  await change("NEW-{id}");
  fireEvent.click(screen.getByRole("switch", { name: opsSource }));
  fireEvent.click(button(t("settings.page.bots")));
  await act(async () => pending.resolve(accepted));
  expect(save.mock.lastCall?.[0]).toMatchObject([
    { source: "NEW-{id}" },
    { source: opsSource, enabled: false },
  ]);
});

test("reports IPC failures", async () => {
  const { preview, save } = await mount();
  const error = vi.spyOn(console, "error").mockImplementation(() => {});
  try {
    preview.mockRejectedValueOnce({ kind: "systemFailed" });
    await change("NEW-{id}");
    save.mockRejectedValueOnce({ kind: "systemFailed" });
    await change("OTHER-{id}");
    expect(error).toHaveBeenCalledTimes(2);
    expect(error).toHaveBeenCalledWith({ kind: "systemFailed" });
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

test("a pending edit uses the list after reopening and deleting another row", async () => {
  const { client, preview } = await mount();
  const accepted = await client.previewPattern("NEW-{id}");
  const pending = pendingPreview();
  preview.mockReturnValue(pending.promise);
  await change("NEW-{id}");
  await reopen();
  await userEvent.click(deletes()[1]);
  await act(async () => pending.resolve(accepted));
  expect((await client.settingsState()).patterns.map((row) => row.source)).toEqual(["NEW-{id}"]);
  expect(input().value).toBe("NEW-{id}");
});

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
  expect(preview.mock.calls).toEqual([["NEW-{id}"], ["NEW-{id}"]]);
  expect(save).toHaveBeenCalledOnce();
});

test("adding after deleting all rows starts with an empty result", async () => {
  await mount();
  await userEvent.click(deletes()[1]);
  await userEvent.click(deletes()[0]);
  await userEvent.click(button(t("settings.grouping.add")));
  screen.getByText(t("pattern.missing_id"));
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
