import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, test, vi } from "vitest";
import { IpcProvider } from "@/ipc/IpcProvider";
import { MockClient } from "@/ipc/mockClient";
import { Settings } from "./Settings";

afterEach(() => {
  vi.restoreAllMocks();
});

async function setup() {
  const user = userEvent.setup();
  const client = new MockClient();
  const save = vi.spyOn(client, "setFading");
  render(
    <IpcProvider client={client}>
      <Settings initialPage="general" />
    </IpcProvider>,
  );
  const display = within(await screen.findByRole("region", { name: "Display" }));
  const field = display.getByRole<HTMLInputElement>("textbox", {
    name: "Fade old pull requests days or more",
  });
  const toggle = display.getByRole("switch", { name: "Fade old pull requests" });
  return { user, save, field, toggle };
}

test("Enter saves the number of days", async () => {
  const { user, save, field } = await setup();
  await user.clear(field);
  await user.type(field, "45{Enter}");
  expect(save).toHaveBeenCalledExactlyOnceWith({ on: true, days: 45 });
});

test("one day uses the singular unit without repeating the number", async () => {
  const { user, field } = await setup();
  await user.clear(field);
  await user.type(field, "1{Enter}");
  screen.getByRole("textbox", { name: "Fade old pull requests day or more" });
});

test("switching off keeps the number visible in the disabled field", async () => {
  const { user, save, field, toggle } = await setup();
  await user.click(toggle);
  expect(save).toHaveBeenCalledExactlyOnceWith({ on: false, days: 30 });
  expect(field.disabled).toBe(true);
  expect(field.value).toBe("30");
});

test.each(["confirmed", "pending"])("switching off keeps a %s edit", async (status) => {
  const { user, save, field, toggle } = await setup();
  if (status === "pending") save.mockResolvedValueOnce(undefined);
  await user.clear(field);
  await user.type(field, "45");
  await user.click(toggle);
  expect(save.mock.calls).toEqual([[{ on: true, days: 45 }], [{ on: false, days: 45 }]]);
  expect(field.value).toBe("45");
});

test.each(["", "0", "366"])("leaving the field restores the saved days for '%s'", async (text) => {
  const { user, save, field } = await setup();
  await user.clear(field);
  if (text) await user.type(field, text);
  await user.tab();
  expect(save).not.toHaveBeenCalled();
  expect(field.value).toBe("30");
});

test("a failed change restores both saved values", async () => {
  const { user, save, field, toggle } = await setup();
  vi.spyOn(console, "error").mockImplementation(() => {});
  save.mockResolvedValueOnce(undefined).mockRejectedValueOnce(new Error("failed"));
  await user.clear(field);
  await user.type(field, "45");
  await user.click(toggle);
  expect(save).toHaveBeenLastCalledWith({ on: false, days: 45 });
  await waitFor(() => expect(field.value).toBe("30"));
  expect(toggle.getAttribute("aria-checked")).toBe("true");
  expect(field.disabled).toBe(false);
});
