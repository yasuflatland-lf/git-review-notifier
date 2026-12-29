import { render, screen } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { ActorActionLine } from "./ActorActionLine";
import { listFixtures, now } from "./listFixtures";

test("names the button in reading order and describes it with the excerpt", () => {
  const { fix } = listFixtures();
  const line = fix.actorLines[1];
  render(
    <>
      <span id="title">{fix.title.text}</span>
      <ActorActionLine line={line} titleId="title" selected now={now} onOpen={vi.fn()} />
    </>,
  );
  const button = screen.getByRole("button", {
    name: "ken Replied 2 Fix token refresh race 18m ago",
    description: line.excerpt ?? "",
  });
  expect(button.className).toContain("bg-row-selected-bg");
});
test("keeps each approver's highlight and avatar on the shared line", () => {
  const { ready } = listFixtures();
  const line = ready.actorLines[0];
  for (const actor of line.actors) actor.name.ranges = [{ start: 0, end: 2 }];
  const { container } = render(
    <ActorActionLine line={line} titleId="title" selected={false} now={now} onOpen={vi.fn()} />,
  );
  expect(container.textContent).toContain("mika, ken");
  expect(container.querySelectorAll('[data-slot="avatar"]')).toHaveLength(2);
  expect(Array.from(container.querySelectorAll("mark"), (m) => m.textContent)).toEqual([
    "mi",
    "ke",
  ]);
});

test("lets the line wrap and the badge shrink at larger text sizes", () => {
  const line = listFixtures().fix.actorLines[0];
  render(
    <ActorActionLine line={line} titleId="title" selected={false} now={now} onOpen={vi.fn()} />,
  );
  const button = screen.getByRole("button");
  expect(button.className).toContain("flex-wrap");
  expect(button.className).toContain("gap-x-8");
  const name = screen.getByText("mika");
  expect(name.className).toContain("wrap-anywhere");
  expect(name.className).not.toContain("truncate");
  const badge = screen.getByText("Changes requested");
  expect(badge.parentElement?.className).toContain("min-w-0");
  expect(badge.parentElement?.className).not.toContain("shrink-0");
  expect(badge.className).toContain("min-w-0");
  expect(badge.className).not.toMatch(/shrink-0|whitespace-nowrap/);
});

test.each([true, "row"] as const)(
  "distinguishes the fallback from the selection fill for %s",
  (selected) => {
    const line = listFixtures().fix.actorLines[0];
    render(
      <ActorActionLine
        line={line}
        titleId="title"
        selected={selected}
        now={now}
        onOpen={vi.fn()}
      />,
    );
    const fallback = screen.getByText("MI");
    expect(fallback.className).toContain("bg-avatar-selected-bg");
    expect(fallback.className).toContain("text-row-selected-text");
  },
);

test.each([
  ["wire", "plain"],
  ["team", "plain"],
  ["fix", "pill"],
] as const)("uses the requested badge variant for %s", (fixture, variant) => {
  const line = listFixtures()[fixture].actorLines[0];
  const { container } = render(
    <ActorActionLine line={line} titleId="title" selected={false} now={now} onOpen={vi.fn()} />,
  );
  expect(container.querySelector('[data-slot="badge"]')?.getAttribute("data-variant")).toBe(
    variant,
  );
});
