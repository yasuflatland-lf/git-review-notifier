import { fireEvent, render, screen } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { I18nProvider } from "@/i18n";
import type { MergeReadinessDto } from "@/ipc/generated/MergeReadinessDto";
import en from "../../locales/en.json";
import ja from "../../locales/ja.json";
import { listFixtures } from "./listFixtures";
import { StatusLine } from "./StatusLine";

test.each([
  ["en", en],
  ["ja", ja],
] as const)("renders each fixture and opens only its supplied URL in %s", (tag, m) => {
  const { ready, blocked, waiting } = listFixtures();
  const names = m["status.check_names"].replace("{first}", "unit-test").replace("{next}", "lint");
  for (const [row, expected] of [
    [ready, m["status.ready"]],
    [blocked, m["status.blocker.failed_checks"].replace("{names}", names)],
    [waiting, m["status.wait.more_approvals_needed"]],
  ] as const) {
    const onOpen = vi.fn();
    const { unmount } = render(
      <I18nProvider tag={tag}>
        {row.statusLine && <StatusLine status={row.statusLine} selected={false} onOpen={onOpen} />}
      </I18nProvider>,
    );
    const button = screen.getByRole("button");
    expect(button.textContent).toBe(expected);
    fireEvent.click(button);
    expect(onOpen.mock.calls).toEqual([[row.statusLine?.url]]);
    unmount();
  }
});
test.each([
  ["en", en],
  ["ja", ja],
] as const)("composes ordered blockers, wait reasons and the ready note in %s", (tag, m) => {
  function join(...items: string[]) {
    return items.reduce((a, b) => m["status.join"].replace("{first}", a).replace("{next}", b));
  }
  function check(readiness: MergeReadinessDto, expected: string) {
    const { unmount } = render(
      <I18nProvider tag={tag}>
        <StatusLine status={{ readiness, url: "checks" }} selected onOpen={vi.fn()} />
      </I18nProvider>,
    );
    expect(screen.getByRole("button").textContent).toBe(expected);
    unmount();
  }
  check(
    { kind: "ready", nonRequiredCheckFailed: true },
    join(m["status.ready"], m["status.non_required_check_failed"]),
  );
  check(
    {
      kind: "waiting",
      reasons: [
        { kind: "draft" },
        { kind: "computing" },
        { kind: "unknown" },
        { kind: "checksRunning" },
        { kind: "moreApprovalsNeeded" },
      ],
    },
    join(
      m["status.wait.draft"],
      m["status.wait.computing"],
      m["status.wait.unknown"],
      m["status.wait.checks_running"],
      m["status.wait.more_approvals_needed"],
    ),
  );
  const checks = ["build", "lint", "test", "format", "docs"].map((name) => ({ name, url: name }));
  const names = ["build", "lint", "test"].reduce((a, b) =>
    m["status.check_names"].replace("{first}", a).replace("{next}", b),
  );
  const more = m["status.more_checks"].other.replace("{names}", names).replace("{count}", "2");
  check(
    {
      kind: "blocked",
      blockers: [{ kind: "behindBase" }, { kind: "failedChecks", checks }, { kind: "conflict" }],
    },
    join(
      m["status.blocker.behind_base"],
      m["status.blocker.failed_checks"].replace("{names}", more),
      m["status.blocker.conflict"],
    ),
  );
});
