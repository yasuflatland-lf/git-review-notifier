import { act, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StrictMode, useEffect, useState } from "react";
import { afterEach, expect, test, vi } from "vitest";
import { createFixtures } from "@/ipc/fixtures";
import type { LoginFailureDto } from "@/ipc/generated/LoginFailureDto";
import type { PanelStateDto } from "@/ipc/generated/PanelStateDto";
import { IpcProvider, useIpc } from "@/ipc/IpcProvider";
import { MockClient } from "@/ipc/mockClient";
import { Login } from "./Login";

function Host() {
  const ipc = useIpc();
  const [panel, setPanel] = useState<PanelStateDto | null>(null);
  useEffect(() => {
    void ipc.panelState().then(setPanel);
    return ipc.onPanelState(setPanel);
  }, [ipc]);
  return panel?.access.kind === "login" ? (
    <Login state={panel.access.state} account={panel.account} />
  ) : null;
}

async function setup(initial = createFixtures().loggedOut) {
  const user = userEvent.setup();
  const client = new MockClient(Date.now(), initial);
  await act(async () => {
    render(
      <IpcProvider client={client}>
        <Host />
      </IpcProvider>,
    );
  });
  return { client, user };
}

function button(name: string) {
  return screen.getByRole<HTMLButtonElement>("button", { name });
}

afterEach(() => {
  vi.restoreAllMocks();
  vi.useRealTimers();
});

test("defaults to private repositories and sends the chosen scope on each attempt", async () => {
  const { client, user } = await setup();
  const start = vi.spyOn(client, "startLogin");
  await screen.findByRole("group", { name: "Choose a permission" });
  const selected = screen.getByRole<HTMLInputElement>("radio", {
    name: "Include private repositories repo",
    description: /requests write access. The app never writes/,
  });
  expect(selected.checked).toBe(true);
  await user.click(button("Log in with GitHub"));
  expect(start).toHaveBeenCalledWith("privateIncluded");
  screen.getByText("ABCD-EFGH");
  screen.getByRole("progressbar", { name: "Enter the code in your browser" });
  await user.click(button("Cancel"));
  await user.click(screen.getByRole("radio", { name: "Public repositories only public_repo" }));
  await user.click(button("Log in with GitHub"));
  expect(start).toHaveBeenLastCalledWith("publicOnly");
  act(() => client.pushPanelState(createFixtures().done));
  screen.getByText("Logged in as mika");
});

test("waits for the client and selects the first permission it returns", async () => {
  const { loggedOut, permissionChoices } = createFixtures();
  const client = new MockClient(Date.now(), loggedOut);
  const pending = deferredLogin();
  const read = vi.spyOn(client, "permissionChoices").mockImplementation(async () => {
    await pending.promise;
    return permissionChoices.reverse();
  });
  const { container } = render(
    <StrictMode>
      <IpcProvider client={client}>
        <Login state={{ kind: "idle" }} account={null} />
      </IpcProvider>
    </StrictMode>,
  );
  expect(container.firstChild).toBeNull();
  await act(async () => pending.resolve());
  const [first, second] = await screen.findAllByRole<HTMLInputElement>("radio");
  expect(first.value).toBe("publicOnly");
  expect(first.checked).toBe(true);
  await userEvent.setup().click(second);
  expect(second.checked).toBe(true);
  expect(read).toHaveBeenCalledOnce();
});

test("logs a failed permission read and waits to show the login failure", async () => {
  const client = new MockClient();
  const error = new Error("permission_choices failed");
  vi.spyOn(client, "permissionChoices").mockRejectedValue(error);
  const log = vi.spyOn(console, "error").mockImplementation(() => {});
  const { container } = render(
    <IpcProvider client={client}>
      <Login state={{ kind: "failed", failure: { kind: "denied" } }} account={null} />
    </IpcProvider>,
  );
  await vi.waitFor(() => expect(log).toHaveBeenCalledWith(error));
  expect(container.firstChild).toBeNull();
});

test("copies before opening GitHub and still opens it when copying fails", async () => {
  const { client, user } = await setup(createFixtures().showingCode);
  const copy = button("Copy and open browser");
  const url = "https://github.com/login/device";
  const write = vi.spyOn(navigator.clipboard, "writeText");
  const open = vi.spyOn(client, "openTarget");
  await user.click(copy);
  expect(await navigator.clipboard.readText()).toBe("ABCD-EFGH");
  expect(write).toHaveBeenCalledBefore(open);
  expect(open.mock.calls.flat()).toEqual([url]);
  write.mockRejectedValueOnce(new Error());
  await user.click(copy);
  expect(open.mock.calls.flat()).toEqual([url, url]);
});

test("counts down to zero and starts a replacement code at its actual remaining time", async () => {
  vi.useFakeTimers({ toFake: ["Date", "setInterval", "clearInterval"] });
  const { showingCode, loggedOut } = createFixtures();
  const { client } = await setup(showingCode);
  screen.getByText("15:00 left");
  act(() => vi.advanceTimersByTime(1000));
  screen.getByText("14:59 left");
  act(() => vi.advanceTimersByTime(900000));
  screen.getByText("0:00 left");
  vi.setSystemTime(Date.now() + 750);
  act(() =>
    client.pushPanelState({
      ...showingCode,
      access: {
        kind: "login",
        state: {
          kind: "showingCode",
          userCode: "NEW-CODE",
          verificationUrl: "https://github.com/login/device",
          expiresAt: Date.now() + 5000,
        },
      },
    }),
  );
  screen.getByText("NEW-CODE");
  screen.getByText("0:05 left");
  act(() => vi.advanceTimersByTime(1000));
  screen.getByText("0:04 left");
  act(() => client.pushPanelState(loggedOut));
  expect(vi.getTimerCount()).toBe(0);
});

const bannerMessages: Record<LoginFailureDto["kind"], string> = {
  denied: "Login was denied.",
  missingScope: "This token is missing the repo scope.",
  notConfigured: "This build has no OAuth client ID. Use a token.",
  offline: "You're offline.",
  unavailable: "GitHub did not respond.",
};

for (const panel of createFixtures().failedLogins) {
  const { access } = panel;
  if (access.kind !== "login" || access.state.kind !== "failed") {
    throw new Error("Expected a failed login fixture");
  }
  const { kind } = access.state.failure;
  test(`shows the ${kind} login failure in the banner`, async () => {
    await setup(panel);
    expect(screen.getByRole("alert").textContent).toBe(bannerMessages[kind]);
  });
}

test("shows the device failure above the choices and lets the viewer retry", async () => {
  const { user } = await setup(createFixtures().failedLogins[0]);
  expect(screen.getByRole("alert").textContent).toBe("Login was denied.");
  await user.click(button("Log in with GitHub"));
  expect(screen.queryByRole("alert")).toBeNull();
  screen.getByText("ABCD-EFGH");
});

async function openTokenForm() {
  const { client, user } = await setup();
  await user.click(button("Log in with a token"));
  const input = screen.getByLabelText<HTMLInputElement>("Personal access token (classic)");
  return { client, user, input };
}

test("the token link follows the permission even after the form opens", async () => {
  const { client, user } = await openTokenForm();
  const open = vi.spyOn(client, "openTarget");
  const create = button("Create a token on GitHub");
  await user.click(create);
  await user.click(screen.getByRole("radio", { name: /Public repositories only/ }));
  await user.click(create);
  expect(open.mock.calls.flat()).toEqual([
    "https://github.com/settings/tokens/new?scopes=repo",
    "https://github.com/settings/tokens/new?scopes=public_repo",
  ]);
});

test("Enter submits, a missing scope appears once, and a fresh token succeeds", async () => {
  const { user, input } = await openTokenForm();
  expect(button("Log in").disabled).toBe(true);
  await user.type(input, "missing-scope{Enter}");
  expect(screen.getByRole("alert").textContent).toBe("This token is missing the repo scope.");
  expect(screen.getByLabelText("Personal access token (classic)")).toBe(input);
  expect(input.value).toBe("");
  await user.type(input, "valid");
  await user.click(button("Log in"));
  screen.getByText("Logged in as mika");
});

test("handles a rejection without a state event and clears the error for device login", async () => {
  const { client, user, input } = await openTokenForm();
  vi.spyOn(client, "loginWithToken")
    .mockRejectedValueOnce({
      kind: "failed",
      failure: { kind: "missingScope", scope: "publicOnly" },
    })
    .mockRejectedValueOnce({ kind: "systemFailed" });
  await user.type(input, "token{Enter}");
  expect(screen.getByRole("alert").textContent).toBe(
    "This token is missing the public_repo scope.",
  );
  await user.type(input, "token{Enter}");
  expect(screen.getByRole("alert").textContent).toBe("GitHub did not respond.");
  expect(input.value).toBe("");
  await user.click(button("Log in with GitHub"));
  act(() => client.pushPanelState(createFixtures().failedLogins[0]));
  expect(screen.getByRole("alert").textContent).toBe("Login was denied.");
});

function deferredLogin() {
  let resolve!: () => void;
  let reject!: (reason: unknown) => void;
  const promise = new Promise<void>((ok, fail) => {
    resolve = ok;
    reject = fail;
  });
  return { promise, resolve, reject };
}

test("Enter on the token login option moves focus to the token field", async () => {
  const { user } = await setup();
  button("Log in with a token").focus();
  await user.keyboard("{Enter}");
  expect(document.activeElement).toBe(screen.getByLabelText("Personal access token (classic)"));
});

test("blocks device login during a token check and shows the next device failure", async () => {
  const { client, user, input } = await openTokenForm();
  const check = deferredLogin();
  vi.spyOn(client, "loginWithToken").mockReturnValueOnce(check.promise);
  const start = vi.spyOn(client, "startLogin");
  await user.type(input, "token{Enter}");
  const github = button("Log in with GitHub");
  expect(github.disabled).toBe(true);
  await user.click(github);
  expect(start).not.toHaveBeenCalled();
  await act(async () => check.reject({ kind: "failed", failure: { kind: "offline" } }));
  expect(screen.getByRole("alert").textContent).toBe("You're offline.");
  await user.click(github);
  expect(start).toHaveBeenCalledOnce();
  act(() => client.pushPanelState(createFixtures().failedLogins[0]));
  expect(screen.getByRole("alert").textContent).toBe("Login was denied.");
});

test("a double click requests one code and blocks token login until the request finishes", async () => {
  const { client, user, input } = await openTokenForm();
  const request = deferredLogin();
  const start = vi.spyOn(client, "startLogin").mockReturnValue(request.promise);
  const check = vi.spyOn(client, "loginWithToken");
  await user.type(input, "token");
  await user.dblClick(button("Log in with GitHub"));
  expect(start).toHaveBeenCalledOnce();
  expect(button("Log in").disabled).toBe(true);
  expect(input.readOnly).toBe(true);
  await user.click(button("Log in"));
  await user.click(input);
  await user.keyboard("{Enter}");
  expect(check).not.toHaveBeenCalled();
  await act(async () => request.resolve());
  await user.click(button("Log in"));
  expect(check).toHaveBeenCalledWith("token");
});

test("locks the submitted token and clears it before the done event", async () => {
  const { client, user, input } = await openTokenForm();
  const check = deferredLogin();
  vi.spyOn(client, "loginWithToken").mockReturnValueOnce(check.promise);
  await user.type(input, "token{Enter}");
  expect(button("Log in").disabled).toBe(true);
  expect(input.readOnly).toBe(true);
  await user.paste("another");
  expect(input.value).toBe("token");
  await act(async () => check.resolve());
  expect(input.readOnly).toBe(false);
  expect(input.value).toBe("");
  expect(button("Log in").disabled).toBe(true);
});

test.each(["Linux", "Macintosh", "Windows"])(
  "shows organization guidance on %s and tray help only on Linux",
  async (os) => {
    vi.spyOn(navigator, "userAgent", "get").mockReturnValue(`Mozilla/5.0 (${os})`);
    await setup(createFixtures().done);
    screen.getByText(/ask an organization owner to approve the app/);
    expect(Boolean(screen.queryByText(/tray icon is missing/))).toBe(os === "Linux");
  },
);
