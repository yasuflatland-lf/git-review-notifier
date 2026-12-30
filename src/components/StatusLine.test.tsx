import { fireEvent, render, screen } from "@testing-library/react";
import * as fc from "fast-check";
import { describe, expect, test, vi } from "vitest";
import { createTranslator, I18nProvider } from "@/i18n";
import type { FailedCheckDto } from "@/ipc/generated/FailedCheckDto";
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

const namePart = fc.oneof(
  fc.string({ unit: "grapheme", minLength: 1 }),
  fc.constantFrom("{", "}", "$", "{first}", "{next}", "{names}", "{count}", "$&"),
);
const failedCheck = fc.record({
  name: fc.array(namePart, { minLength: 1 }).map((parts) => parts.join("")),
  url: fc.string({ unit: "binary" }),
});
const blocker = fc.oneof(
  fc.constant({ kind: "conflict" } as const),
  fc.constant({ kind: "behindBase" } as const),
  fc.record({
    kind: fc.constant("failedChecks" as const),
    checks: fc.array(failedCheck, { minLength: 1, maxLength: 8 }),
  }),
);

describe.each(["en", "ja"])("StatusLine in %s", (tag) => {
  const t = createTranslator(tag);

  function check(readiness: MergeReadinessDto, expected: string) {
    const { unmount } = render(
      <I18nProvider tag={tag}>
        <StatusLine status={{ readiness, url: "checks" }} selected onOpen={vi.fn()} />
      </I18nProvider>,
    );
    try {
      expect(screen.getByRole("button").textContent).toBe(expected);
    } finally {
      unmount();
    }
  }

  function join(first: string, next: string) {
    return t("status.join", { first, next });
  }

  function failedChecksText(checks: FailedCheckDto[]) {
    const names = checks
      .slice(0, 3)
      .map((check) => check.name)
      .reduce((first, next) => t("status.check_names", { first, next }));
    const count = checks.length - 3;
    return t("status.blocker.failed_checks", {
      names: count > 0 ? t("status.more_checks", { names, count }) : names,
    });
  }

  test("appends the non-required check note to ready", () => {
    check(
      { kind: "ready", nonRequiredCheckFailed: true },
      join(t("status.ready"), t("status.non_required_check_failed")),
    );
  });

  test("joins blockers in the supplied order", () => {
    const distinct = fc.uniqueArray(blocker, { minLength: 1, selector: (item) => item.kind });
    return fc.assert(
      fc.property(distinct, (blockers) => {
        const texts = blockers.map((item) => {
          if (item.kind === "failedChecks") return failedChecksText(item.checks);
          return t(
            item.kind === "conflict" ? "status.blocker.conflict" : "status.blocker.behind_base",
          );
        });
        check({ kind: "blocked", blockers }, texts.reduce(join));
      }),
      { numRuns: 50 },
    );
  });

  test("joins reasons for waiting in the supplied order", () => {
    const waits = [
      ["moreApprovalsNeeded", "status.wait.more_approvals_needed"],
      ["checksRunning", "status.wait.checks_running"],
      ["draft", "status.wait.draft"],
      ["computing", "status.wait.computing"],
      ["unknown", "status.wait.unknown"],
    ] as const;
    return fc.assert(
      fc.property(fc.shuffledSubarray(waits, { minLength: 1 }), (items) => {
        const reasons = items.map(([kind]) => ({ kind }));
        const texts = items.map(([, key]) => t(key));
        check({ kind: "waiting", reasons }, texts.reduce(join));
      }),
      { numRuns: 50 },
    );
  });

  test("names up to three failed checks and counts the rest", () => {
    return fc.assert(
      fc.property(fc.array(failedCheck, { minLength: 1, maxLength: 10 }), (checks) => {
        check(
          { kind: "blocked", blockers: [{ kind: "failedChecks", checks }] },
          failedChecksText(checks),
        );
      }),
      { numRuns: 50 },
    );
  });
});
