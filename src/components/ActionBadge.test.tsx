import { render } from "@testing-library/react";
import { expect, test } from "vitest";
import { listFixtures } from "@/testing/listFixtures";
import { ActionBadge } from "./ActionBadge";

const { fix, ready, wire, followUp, team } = listFixtures();
test.each([
  [fix.actorLines[0], "Changes requested", "pill"],
  [fix.actorLines[1], "Replied 2", "pill"],
  [ready.actorLines[0], "Approved", "pill"],
  [wire.actorLines[0], "Review requested", "plain"],
  [followUp.actorLines[0], "Replied 1", "pill"],
  [team.actorLines[0], "Review requested from your team", "plain"],
] as const)("renders %s with its icon and label", (line, label, look) => {
  const { container } = render(<ActionBadge line={line} />);
  const badge = container.firstElementChild;
  expect(badge?.textContent).toBe(label);
  expect(badge?.getAttribute("data-variant")).toBe(look);
  expect(badge?.querySelector("svg")).toBeTruthy();
});
