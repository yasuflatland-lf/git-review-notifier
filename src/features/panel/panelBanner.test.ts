// @vitest-environment node
import { expect, test } from "vitest";
import { panelBanner } from "./panelBanner";

const update = { version: "0.5.0", url: "https://example.com/releases/0.5.0" };
const reset = new Date(2026, 0, 1, 12, 34).getTime();
const sync = { phase: "idle", lastSuccess: null, failure: null } as const;
const login = { label: "banner.log_in_again", action: { kind: "logIn" } };

for (const available of [null, update]) {
  test.each([
    { failure: { kind: "offline" }, text: { key: "banner.offline" }, button: undefined },
    {
      failure: { kind: "gitHubFailing" },
      text: { key: "banner.github_failing" },
      button: { label: "banner.refresh", action: { kind: "refresh" } },
    },
    { failure: { kind: "loginExpired" }, text: { key: "banner.login_expired" }, button: login },
    { failure: { kind: "loginRevoked" }, text: { key: "banner.login_revoked" }, button: login },
    {
      failure: { kind: "rateLimited", reset },
      text: { key: "banner.rate_limited", params: { time: "12:34" } },
      button: undefined,
    },
  ] as const)(
    `$failure.kind ${available ? "with" : "without"} an update`,
    ({ failure, text, button }) => {
      expect(panelBanner({ ...sync, failure }, available, "en")).toEqual({
        id: failure.kind,
        kind: "failure",
        text,
        button,
      });
    },
  );
}

test("an update without a failure", () => {
  expect(panelBanner(sync, update, "en")).toEqual({
    id: "update",
    kind: "notice",
    text: { key: "banner.update_available", params: { version: update.version } },
    button: { label: "banner.download", action: { kind: "open", url: update.url } },
  });
});

test("neither a failure nor an update", () => {
  expect(panelBanner(sync, null, "en")).toBeUndefined();
});
