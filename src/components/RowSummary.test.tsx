import { render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
import { I18nProvider } from "@/i18n";
import { listFixtures, now } from "@/testing/listFixtures";
import { RowSummary } from "./RowSummary";

test("the action and actor truncate while the time stays visible", () => {
  const { fix } = listFixtures();
  render(<RowSummary row={fix} now={now} id="fix" />);
  for (const [part, value, style] of [
    ["action", "Changes requested", "truncate"],
    ["actor", "mika and 1 more", "truncate"],
    ["time", "5m ago", "shrink-0"],
  ]) {
    const element = document.getElementById(`fix-${part}`);
    expect(element?.textContent).toBe(value);
    expect(element?.classList.contains(style)).toBe(true);
  }
});

test("failed checks omit check names and absent approvers", () => {
  const { failing } = listFixtures();
  const { container } = render(<RowSummary row={failing} now={now} id="fail" />);
  screen.getByText("Checks failed");
  expect(container.textContent).not.toContain("integration");
  expect(document.getElementById("fail-actor")).toBeNull();
});

test("ready omits the non-required check note", () => {
  const { ready } = listFixtures();
  if (ready.summary?.signal.kind !== "status" || ready.summary.signal.readiness.kind !== "ready")
    throw Error("Expected ready");
  ready.summary.signal.readiness.nonRequiredCheckFailed = true;
  render(<RowSummary row={ready} now={now} id="ready" />);
  expect(document.getElementById("ready-action")?.textContent).toBe("Ready to merge");
});

test.each([
  ["en", "mika and 11 more"],
  ["ja", "mika ほか11人"],
] as const)("counts other approvers in %s", (tag, text) => {
  const { ready } = listFixtures();
  if (!ready.summary) throw Error("Expected summary");
  ready.summary.others = 11;
  render(
    <I18nProvider tag={tag}>
      <RowSummary row={ready} now={now} id="ready" />
    </I18nProvider>,
  );
  screen.getByText(text);
});
