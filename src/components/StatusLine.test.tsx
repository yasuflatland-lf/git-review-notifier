import { fireEvent, render, screen } from "@testing-library/react";
import * as fc from "fast-check";
import { describe, expect, test, vi } from "vitest";
import { createTranslator, I18nProvider } from "@/i18n";
import type { MergeReadinessDto } from "@/ipc/generated/MergeReadinessDto";
import { listFixtures } from "@/testing/listFixtures";
import en from "../../locales/en.json";
import ja from "../../locales/ja.json";
import { pressed, selection } from "./listStyles";
import { StatusLabel, StatusLine } from "./StatusLine";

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
    expect(button.hasAttribute("data-selected")).toBe(false);
    expect(button.className.replace(pressed, "")).not.toMatch(/\bbg-|inset-ring/);
    expect(button.className).toContain("text-11");
    expect(button.className.includes("font-semibold")).toBe(false);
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
const checkName = fc.array(namePart, { minLength: 1 }).map((parts) => parts.join(""));
const failedChecks = fc.record({
  kind: fc.constant("failedChecks" as const),
  names: fc.array(checkName, { maxLength: 3 }),
  more: fc.integer({ min: 0, max: 7 }),
});
const blocker = fc.oneof(
  fc.constant({ kind: "conflict" } as const),
  fc.constant({ kind: "behindBase" } as const),
  failedChecks,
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
      const button = screen.getByRole("button");
      expect(button.className).toContain(selection);
      expect(button.className.replace(selection, "").replace(pressed, "")).not.toMatch(
        /\bbg-|inset-ring/,
      );
      expect(button.querySelector("svg")?.classList).toContain(
        `text-status-line-${readiness.kind}-icon`,
      );
      expect(button.textContent).toBe(expected);
    } finally {
      unmount();
    }
  }

  function join(first: string, next: string) {
    return t("status.join", { first, next });
  }

  function failedChecksText(checkNames: string[], count: number) {
    const names = checkNames.length
      ? checkNames.reduce((first, next) => t("status.check_names", { first, next }))
      : "";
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
    const distinct = fc.uniqueArray(blocker, { selector: (item) => item.kind });
    return fc.assert(
      fc.property(distinct, (blockers) => {
        const texts = blockers.map((item) => {
          if (item.kind === "failedChecks") return failedChecksText(item.names, item.more);
          return t(
            item.kind === "conflict" ? "status.blocker.conflict" : "status.blocker.behind_base",
          );
        });
        check({ kind: "blocked", blockers }, texts.length ? texts.reduce(join) : "");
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
      fc.property(fc.shuffledSubarray(waits), (items) => {
        const reasons = items.map(([kind]) => ({ kind }));
        const texts = items.map(([, key]) => t(key));
        check({ kind: "waiting", reasons }, texts.length ? texts.reduce(join) : "");
      }),
      { numRuns: 50 },
    );
  });

  test("joins the supplied check names and shows only a positive remaining count", () => {
    return fc.assert(
      fc.property(failedChecks, (item) => {
        check({ kind: "blocked", blockers: [item] }, failedChecksText(item.names, item.more));
      }),
      { numRuns: 50 },
    );
  });
});

test.each(["ready", "blocked", "waiting"] as const)(
  "only the %s icon carries the status color in the summary and selected details",
  (kind) => {
    const { statusLine } = listFixtures()[kind];
    if (!statusLine) throw new Error(`no status line in the ${kind} fixture`);
    render(
      <I18nProvider tag="en">
        <StatusLabel readiness={statusLine.readiness} summaryId="summary" />
        <StatusLine status={statusLine} selected onOpen={vi.fn()} />
      </I18nProvider>,
    );
    const button = screen.getByRole("button");
    expect(button.className).not.toContain("text-status-line-");
    const summary = document.getElementById("summary");
    expect(summary?.previousElementSibling?.classList).toContain(`text-status-line-${kind}-icon`);
    expect(summary?.previousElementSibling?.classList).toContain("size-badge-icon");
    expect(summary?.previousElementSibling?.classList).toContain("stroke-badge-icon");
    expect(summary?.classList).toContain("text-row-secondary-text");
    expect(button.classList).toContain("gap-8");
    const icon = button.querySelector("svg");
    expect(icon?.classList).toContain(`text-status-line-${kind}-icon`);
    expect(icon?.classList).toContain("size-13");
    expect(icon?.classList).not.toContain("stroke-badge-icon");
    expect(icon?.parentElement?.className).toBe("flex w-21 shrink-0 justify-center");
    expect(button.lastElementChild?.classList).toContain("text-row-primary-text");
    for (const label of [summary, button.lastElementChild]) {
      expect(label?.className).not.toContain("text-status-line-");
      expect(label?.classList).toContain("font-normal");
    }
    if (kind === "blocked") {
      expect(screen.getByText("unit-test, lint").classList).toContain(
        "text-status-line-detail-text",
      );
    }
  },
);
