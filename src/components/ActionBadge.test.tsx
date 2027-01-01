import { render } from "@testing-library/react";
import * as fc from "fast-check";
import { expect, test } from "vitest";
import { createTranslator } from "@/i18n";
import { listFixtures } from "@/testing/listFixtures";
import { ActionBadge } from "./ActionBadge";

const { fix, ready, wire, team } = listFixtures();
test.each([
  [fix.actorLines[0], "Changes requested"],
  [ready.actorLines[0], "Approved"],
  [wire.actorLines[0], "Review requested"],
  [team.actorLines[0], "Review requested from your team"],
] as const)("renders %s with its icon and label", (line, label) => {
  const { container } = render(<ActionBadge line={line} />);
  const badge = container.firstElementChild;
  expect(badge?.textContent).toBe(label);
  expect(badge?.className).not.toMatch(/\bbg-|inset-ring/);
  expect(badge?.getAttribute("data-variant")).toBe("plain");
  expect(badge?.querySelector("svg")).toBeTruthy();
});

test("a reply badge shows the number of unanswered comments", () => {
  const t = createTranslator("en");
  const line = fix.actorLines[1];
  const reply = line.activity;
  if (reply.kind !== "replied") throw new Error("Expected a reply in the fix fixture");
  return fc.assert(
    fc.property(fc.integer({ min: 1, max: 999 }), (count) => {
      const activity = { ...reply, unansweredComments: count };
      const { container, unmount } = render(<ActionBadge line={{ ...line, activity }} />);
      try {
        const badge = container.firstElementChild;
        expect(badge?.textContent).toBe(t("action.replied", { count }));
        expect(badge?.className).not.toMatch(/\bbg-|inset-ring/);
        expect(badge?.getAttribute("data-variant")).toBe("plain");
        expect(badge?.querySelector("svg")).toBeTruthy();
      } finally {
        unmount();
      }
    }),
    { numRuns: 50 },
  );
});
