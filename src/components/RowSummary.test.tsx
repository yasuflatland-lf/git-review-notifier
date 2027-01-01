import { render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
import { I18nProvider } from "@/i18n";
import { listFixtures } from "@/testing/listFixtures";
import { RowSummary } from "./RowSummary";

test("the blocker comes first only when closed, followed by status, people and the muted mark", () => {
  const { fix } = listFixtures();
  if (!fix.summary?.lead) throw Error("Expected a lead");
  fix.summary.lead.ranges = [{ start: 0, end: 2 }];
  fix.summary.blockers = [{ kind: "conflict" }];
  fix.muted = true;
  const { container, rerender } = render(<RowSummary row={fix} id="fix" />);
  const tags = () => Array.from(container.querySelectorAll('[data-slot="tag"]'));
  const [blocker, status, people] = tags();
  const muted = screen.getByRole("img", { name: /Muted/ });
  expect(Array.from(container.firstElementChild?.children ?? [])).toEqual([
    blocker,
    status,
    people,
    muted,
  ]);
  expect(blocker.textContent).toBe("");
  expect(blocker.firstElementChild).toBe(screen.getByRole("img", { name: "Conflicts" }));
  expect(blocker.classList).toContain("px-5");
  expect(status.classList).toContain("shrink-0");
  expect(status.querySelector(".truncate")?.textContent).toBe("Changes requested");
  expect(people.classList).toContain("min-w-0");
  expect(people.id).toBe("fix-actor");
  expect(people.textContent).toBe("mika +1");
  const name = people.querySelector(".truncate");
  expect(name?.textContent).toBe("mika");
  expect(name?.nextSibling?.nodeType).toBe(Node.TEXT_NODE);
  expect(name?.nextSibling?.textContent).toBe(" +1");
  expect(name?.parentElement?.classList).toContain("whitespace-pre");
  expect(name?.querySelector("mark")?.textContent).toBe("mi");
  rerender(<RowSummary row={fix} id="fix" expanded />);
  expect(tags().map((tag) => tag.textContent)).toEqual(["Changes requested", "mika +1"]);
  expect(screen.queryByRole("img", { name: "Conflicts" })).toBeNull();
});

test("failed checks omit check names and absent approvers", () => {
  const { failing } = listFixtures();
  const { container } = render(<RowSummary row={failing} id="fail" />);
  expect(container.querySelectorAll('[data-slot="tag"]')).toHaveLength(1);
  expect(screen.getByText("Checks failed").closest('[data-slot="tag"]')).toBeTruthy();
  expect(screen.queryByRole("img")).toBeNull();
  expect(container.textContent).not.toContain("integration");
  expect(document.getElementById("fail-actor")).toBeNull();
});

test("ready omits the non-required check note", () => {
  const { ready } = listFixtures();
  if (ready.summary?.signal.kind !== "status" || ready.summary.signal.readiness.kind !== "ready")
    throw Error("Expected ready");
  ready.summary.signal.readiness.nonRequiredCheckFailed = true;
  render(<RowSummary row={ready} id="ready" />);
  expect(document.getElementById("ready-action")?.textContent).toBe("Ready to merge");
});

test.each([
  ["en", "mika", 0],
  ["en", "mika +1", 1],
  ["ja", "mika ほか1人", 1],
  ["en", "mika +11", 11],
  ["ja", "mika ほか11人", 11],
] as const)("counts other approvers in %s", (tag, text, count) => {
  const { ready } = listFixtures();
  if (!ready.summary) throw Error("Expected summary");
  ready.summary.others = count;
  render(
    <I18nProvider tag={tag}>
      <RowSummary row={ready} id="ready" />
    </I18nProvider>,
  );
  const people = document.getElementById("ready-actor");
  expect(people?.textContent).toBe(text);
  expect(people?.querySelector(".truncate")?.textContent).toBe("mika");
});
