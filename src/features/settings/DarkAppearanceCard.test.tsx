import { act, fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, test, vi } from "vitest";
import { IpcProvider } from "@/ipc/IpcProvider";
import { MockClient } from "@/ipc/mockClient";
import { Settings } from "./Settings";

afterEach(() => {
  vi.restoreAllMocks();
});

function color() {
  return document.documentElement.style.getPropertyValue("--dark-background");
}

async function setup() {
  const user = userEvent.setup();
  const client = new MockClient();
  const push = client.setDarkAppearance.bind(client);
  const save = vi.spyOn(client, "setDarkAppearance");
  render(
    <IpcProvider client={client}>
      <Settings initialPage="general" />
    </IpcProvider>,
  );
  const display = within(await screen.findByRole("region", { name: "Display" }));
  const background = display.getByRole("slider", { name: "Dark mode background" });
  background.focus();
  return { user, client, push, save, background, display };
}

test("each arrow press saves both levels and an older push leaves the newer preview intact", async () => {
  const { user, save, background, push } = await setup();
  save.mockResolvedValue(undefined);
  await user.keyboard("{ArrowRight}{ArrowRight}");
  expect(save.mock.calls).toEqual([[{ background: 51, text: 50 }], [{ background: 52, text: 50 }]]);
  const preview = color();
  await act(() => push({ background: 51, text: 50 }));
  expect(background.getAttribute("aria-valuenow")).toBe("52");
  expect(color()).toBe(preview);
  await act(() => push({ background: 52, text: 50 }));
  await act(() => push({ background: 0, text: 50 }));
  expect(background.getAttribute("aria-valuenow")).toBe("0");
  expect(color()).toBe("#000000");
});

function sliderRoot(background: HTMLElement) {
  const target = background.closest<HTMLElement>('[data-slot="slider"]');
  if (!target) throw new Error("Missing slider root");
  const captured = new Set<number>();
  target.setPointerCapture = (id) => captured.add(id);
  target.hasPointerCapture = (id) => captured.has(id);
  target.releasePointerCapture = (id) => {
    if (captured.delete(id)) {
      queueMicrotask(() => fireEvent.lostPointerCapture(target, { pointerId: id }));
    }
  };
  target.getBoundingClientRect = () => new DOMRect(0, 0, 144, 21);
  return target;
}

async function dragBack(user: ReturnType<typeof userEvent.setup>, background: HTMLElement) {
  const target = sliderRoot(background);
  const start = Number(background.getAttribute("aria-valuenow"));
  await user.pointer({ target, keys: "[MouseLeft>]", coords: { clientX: 36 } });
  expect(background.getAttribute("aria-valuenow")).toBe("25");
  await user.pointer({ target, coords: { clientX: (144 * start) / 100 } });
  await user.pointer("[/MouseLeft]");
}

test("a drag back to the start saves nothing and leaves later pushes visible", async () => {
  const { user, save, background, push } = await setup();
  await dragBack(user, background);
  expect(save).not.toHaveBeenCalled();
  await act(() => push({ background: 0, text: 50 }));
  expect(background.getAttribute("aria-valuenow")).toBe("0");
  expect(color()).toBe("#000000");
});

test("a drag back to the start still lets a failed save restore the saved levels", async () => {
  const { user, save, background } = await setup();
  const original = color();
  let rejectSave: (error: Error) => void;
  save.mockReturnValueOnce(
    new Promise((_, reject) => {
      rejectSave = reject;
    }),
  );
  vi.spyOn(console, "error").mockImplementation(() => {});

  await user.keyboard("{Home}");
  await dragBack(user, background);
  expect(save).toHaveBeenCalledTimes(1);
  expect(background.getAttribute("aria-valuenow")).toBe("0");
  expect(color()).toBe("#000000");
  await act(async () => rejectSave(new Error("Save failed")));
  expect(background.getAttribute("aria-valuenow")).toBe("50");
  expect(color()).toBe(original);
});

test("a drag previews across settings pushes and saves only on release", async () => {
  const { user, client, save, background } = await setup();
  const target = sliderRoot(background);
  const original = color();
  await user.pointer({ target, keys: "[MouseLeft>]", coords: { clientX: 36 } });
  await user.pointer({ target, coords: { clientX: 108 } });
  const preview = color();
  expect(preview).not.toBe(original);
  await act(() => client.setBotTrusted("dependabot[bot]", true));
  expect(background.getAttribute("aria-valuenow")).toBe("75");
  expect(color()).toBe(preview);
  expect(save).not.toHaveBeenCalled();
  await user.pointer("[/MouseLeft]");
  expect(save.mock.calls).toEqual([[{ background: 75, text: 50 }]]);
  expect((await client.panelState()).darkAppearance).toEqual({ background: 75, text: 50 });
});

test.each([false, true])(
  "a rejected save restores the saved colors (left General: %s)",
  async (leave) => {
    const { user, save, background } = await setup();
    const original = color();
    let rejectSave: (error: Error) => void;
    save.mockReturnValueOnce(
      new Promise((_, reject) => {
        rejectSave = reject;
      }),
    );
    vi.spyOn(console, "error").mockImplementation(() => {});
    await user.keyboard("{Home}");
    expect(color()).toBe("#000000");
    if (leave) await user.click(screen.getByRole("button", { name: "Bots" }));
    await act(async () => rejectSave(new Error("Save failed")));
    expect(color()).toBe(original);
    if (!leave) expect(background.getAttribute("aria-valuenow")).toBe("50");
  },
);

test("rejecting an older save keeps the newer preview", async () => {
  const { user, save, background } = await setup();
  let rejectOlderSave: (error: Error) => void;
  const older = new Promise<void>((_, reject) => {
    rejectOlderSave = reject;
  });
  save.mockReturnValueOnce(older).mockResolvedValueOnce(undefined);
  vi.spyOn(console, "error").mockImplementation(() => {});

  await user.keyboard("{End}{Home}");
  expect(save.mock.calls).toEqual([[{ background: 100, text: 50 }], [{ background: 0, text: 50 }]]);
  expect(color()).toBe("#000000");

  await act(async () => rejectOlderSave(new Error("Save failed")));
  expect(background.getAttribute("aria-valuenow")).toBe("0");
  expect(color()).toBe("#000000");
});

test("the warning follows the background level", async () => {
  const { user, display } = await setup();
  const warning = display.getByRole("status");
  expect(warning.textContent).toBe("");
  await user.keyboard("{End}");
  expect(warning.textContent).toBe("Some text is hard to read with this combination.");
});

test("reset saves both defaults and is disabled while both are selected", async () => {
  const { user, display, save } = await setup();
  const reset = display.getByRole<HTMLButtonElement>("button", { name: "Reset to default" });
  expect(reset.disabled).toBe(true);
  display.getByRole("slider", { name: "Dark mode text" }).focus();
  await user.keyboard("{Home}");
  expect(save).toHaveBeenCalledWith({ background: 50, text: 0 });
  expect(reset.disabled).toBe(false);
  await user.click(reset);
  expect(save).toHaveBeenLastCalledWith({ background: 50, text: 50 });
  expect(reset.disabled).toBe(true);
});

test("returning to the starting level still previews it while the first save arrives", async () => {
  const { user, save, background, push } = await setup();
  save.mockResolvedValue(undefined);
  const original = color();
  await user.keyboard("{ArrowRight}{ArrowLeft}");
  await act(() => push({ background: 51, text: 50 }));
  expect(background.getAttribute("aria-valuenow")).toBe("50");
  expect(color()).toBe(original);
});
