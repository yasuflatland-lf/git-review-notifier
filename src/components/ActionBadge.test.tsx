import { render } from "@testing-library/react";
import { expect, test } from "vitest";
import { ActionBadge } from "./ActionBadge";
import { listFixtures } from "./listFixtures";

const { fix, ready, wire, team } = listFixtures();
test.each([
  [fix.actorLines[0], "Changes requested", "pill"],
  [fix.actorLines[1], "Replied 2", "pill"],
  [ready.actorLines[0], "Approved", "pill"],
  [wire.actorLines[0], "Review requested", "plain"],
  [team.actorLines[0], "Review requested from your team", "plain"],
] as const)("renders %s with its icon and label", (line, label, look) => {
  const props = {
    action: line.action,
    reviewRequestTarget: line.reviewRequestTarget,
    count: line.unansweredComments,
    look,
  };
  const { container, rerender } = render(<ActionBadge {...props} selected={false} />);
  const badge = container.firstElementChild;
  expect(badge?.textContent).toBe(label);
  expect(badge?.getAttribute("data-variant")).toBe(look);
  expect(badge?.querySelector("svg")).toBeTruthy();
  rerender(<ActionBadge {...props} selected />);
  expect(badge?.className).toContain(
    line.action === "changesRequested"
      ? "bg-action-badge-selected-changes-requested-bg"
      : "text-action-badge-selected-text",
  );
});
