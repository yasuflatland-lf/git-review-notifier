import { render, screen } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { listFixtures, now } from "@/testing/listFixtures";
import { ActorActionLine } from "./ActorActionLine";

test("names the button in reading order and describes it with the excerpt", () => {
  const { fix } = listFixtures();
  const line = fix.actorLines[1];
  if (line.activity.kind !== "replied") throw new Error("Expected a reply");
  render(
    <>
      <span id="title">{fix.title.text}</span>
      <ActorActionLine line={line} titleId="title" selected now={now} onOpen={vi.fn()} />
    </>,
  );
  const button = screen.getByRole("button", {
    name: "ken Replied 2 Fix token refresh race 18m",
    description: line.activity.excerpt ?? "",
  });
  expect(button.hasAttribute("data-selected")).toBe(true);
  expect(button.classList).toContain("text-11");
  expect(button.querySelector("time")?.dateTime).toBe(new Date(line.time).toISOString());
  const actor = screen.getByText("ken");
  expect(actor.closest(".text-11, .text-13")).toBe(button);
  expect(actor.classList).toContain("font-medium");
});
test("keeps each approver's highlight and avatar on the shared line", () => {
  const { ready } = listFixtures();
  const line = ready.actorLines[0];
  if (line.activity.kind !== "approved") throw new Error("Expected an approval");
  for (const actor of line.activity.by) actor.name.ranges = [{ start: 0, end: 2 }];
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

test("shows one uppercase letter when an avatar image fails", ({ onTestFinished }) => {
  vi.stubGlobal(
    "Image",
    class extends EventTarget {
      complete = true;
      src = "";
      naturalWidth = 0;
    },
  );
  onTestFinished(() => {
    vi.unstubAllGlobals();
  });
  const { ready } = listFixtures();
  render(
    <ActorActionLine
      line={ready.actorLines[0]}
      titleId="title"
      selected={false}
      now={now}
      onOpen={vi.fn()}
    />,
  );
  screen.getByText("M");
  screen.getByText("K");
});

test.each([
  ["wire", "plain"],
  ["team", "plain"],
  ["fix", "plain"],
] as const)("uses the requested badge variant for %s", (fixture, variant) => {
  const line = listFixtures()[fixture].actorLines[0];
  const { container } = render(
    <ActorActionLine line={line} titleId="title" selected={false} now={now} onOpen={vi.fn()} />,
  );
  expect(container.querySelector('[data-slot="badge"]')?.getAttribute("data-variant")).toBe(
    variant,
  );
});
