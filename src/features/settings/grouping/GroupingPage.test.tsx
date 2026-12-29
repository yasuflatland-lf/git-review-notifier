import { act, fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { createTranslator } from "@/i18n";
import { opsSource, plaSource } from "@/ipc/fixtures";
import type { PatternPreviewDto } from "@/ipc/generated/PatternPreviewDto";
import { IpcProvider } from "@/ipc/IpcProvider";
import { MockClient } from "@/ipc/mockClient";
import { GroupingPage } from "./GroupingPage";

const t = createTranslator("en");
const plaHeading = "3 pull requests group under PLA-482";
const opsHeading = "2 pull requests group under OPS-17";
const button = (name: string) => screen.getByRole("button", { name });
const input = () => screen.getByRole<HTMLInputElement>("textbox");
const deletes = () => screen.getAllByRole("button", { name: t("settings.grouping.delete") });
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
  const state = await client.settingsState();
  const save = vi.spyOn(client, "savePatterns");
  const preview = vi.spyOn(client, "previewPattern");
  const page = render(
    <IpcProvider client={client}>
      <GroupingPage state={state} />
    </IpcProvider>,
  );
  await screen.findByText(plaHeading);
  return { client, save, preview, unmount: page.unmount };
}

test("the first pattern previews on mount and selecting a source shows its rows", async () => {
  const { client, preview } = await mount();
  expect(preview).toHaveBeenCalledWith(plaSource);
  screen.getByText(t("settings.grouping.description"));
  screen.getByText(t("settings.grouping.hint"));
  expect(screen.getByText("PLA-482 3/3").tagName).toBe("MARK");
  fireEvent.click(screen.getByText("PLA-482 3/3"));
  expect(client.openedUrls).toEqual(["https://github.com/acme/platform/pull/903"]);
  await userEvent.click(button(opsSource));
  expect(input().value).toBe(opsSource);
  screen.getByText(opsHeading);
  screen.getByText(t("settings.grouping.unmatched", { count: 8 }));
});

test("adding focuses an enabled blank row and each keystroke previews the draft", async () => {
  const { save, preview } = await mount();
  const user = userEvent.setup();
  await user.click(button(t("settings.grouping.add")));
  expect(document.activeElement).toBe(input());
  expect(input().value).toBe("");
  screen.getByRole("switch", { name: t("settings.grouping.blank"), checked: true });
  screen.getByText(t("pattern.missing_id"));
  expect(save).not.toHaveBeenCalled();
  await change("OPS-{id} part {");
  await user.keyboard("n}");
  expect(preview.mock.calls.slice(-3)).toEqual([
    ["OPS-{id} part {"],
    ["OPS-{id} part {n"],
    [opsSource],
  ]);
  screen.getByText(opsHeading);
  expect(save.mock.lastCall?.[0].map((row) => row.source)).toEqual([
    plaSource,
    opsSource,
    opsSource,
  ]);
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
    expect(screen.getByText(plaHeading).closest("[data-dimmed]")?.getAttribute("data-dimmed")).toBe(
      "true",
    );
    expect(save).not.toHaveBeenCalled();
    await userEvent.click(screen.getByRole("switch", { name: draft }));
    expect(save.mock.lastCall?.[0][0]).toMatchObject({ source: plaSource, enabled: false });
    await userEvent.click(button(opsSource));
    expect(screen.getByText(opsHeading).closest("[data-dimmed]")?.getAttribute("data-dimmed")).toBe(
      "false",
    );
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
    const { save } = await mount();
    const handle = screen.getAllByRole("button", { name: t("settings.grouping.drag") })[0];
    fireEvent.pointerDown(handle, { button: 0, pointerId: 5 });
    fireEvent.pointerMove(button(opsSource), { pointerId: 5 });
    expect(save.mock.lastCall?.[0].map((row) => row.source)).toEqual([opsSource, plaSource]);
    fireEvent[end](document.body, { pointerId: 5 });
    fireEvent.pointerMove(button(opsSource), { pointerId: 5 });
    expect(save).toHaveBeenCalledOnce();
  },
);

test("delete saves immediately and undo restores position, selection and focus", async () => {
  const { save } = await mount();
  const user = userEvent.setup();
  await user.click(deletes()[0]);
  expect(save.mock.lastCall?.[0].map((row) => row.source)).toEqual([opsSource]);
  expect(document.activeElement).toBe(button(opsSource));
  await user.click(button(t("settings.grouping.undo")));
  expect(save.mock.lastCall?.[0].map((row) => row.source)).toEqual([plaSource, opsSource]);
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
  expect(screen.getByText(plaHeading).closest("[data-dimmed=true]")).toBeTruthy();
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
  const { client, preview, save } = await mount();
  const pending = pendingPreview();
  preview.mockReturnValueOnce(pending.promise);
  await change("NEW-{id}");
  button(opsSource).focus();
  await userEvent.keyboard("{Alt>}{ArrowUp}{/Alt}");
  expect(save.mock.lastCall?.[0].map((row) => row.source)).toEqual([opsSource, plaSource]);
  await act(async () => pending.resolve(await client.previewPattern("NEW-{id}")));
  expect(save.mock.lastCall?.[0].map((row) => row.source)).toEqual([opsSource, "NEW-{id}"]);
  screen.getByText(opsHeading);
});

test("a pending edit saves after unmount with the latest switches", async () => {
  const { client, preview, save, unmount } = await mount();
  const pending = pendingPreview();
  preview.mockReturnValueOnce(pending.promise);
  await change("NEW-{id}");
  fireEvent.click(screen.getByRole("switch", { name: opsSource }));
  unmount();
  pending.resolve(await client.previewPattern("NEW-{id}"));
  await pending.promise;
  expect(save.mock.lastCall?.[0]).toMatchObject([
    { source: "NEW-{id}" },
    { source: opsSource, enabled: false },
  ]);
});

test("reports IPC failures", async () => {
  const { preview, save } = await mount();
  const error = vi.spyOn(console, "error").mockImplementation(() => {});
  try {
    preview.mockRejectedValueOnce({ kind: "notWired" });
    await change("NEW-{id}");
    save.mockRejectedValueOnce({ kind: "notWired" });
    await change("OTHER-{id}");
    expect(error).toHaveBeenCalledTimes(2);
    expect(error).toHaveBeenCalledWith({ kind: "notWired" });
  } finally {
    error.mockRestore();
  }
});
