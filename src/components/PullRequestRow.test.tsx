import { fireEvent, render, screen } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { listFixtures, now } from "./listFixtures";
import { PullRequestRow } from "./PullRequestRow";
import { actorId, rowId, statusId } from "./rowIds";

test("keeps the title and line buttons separate and selects both badges through the row", () => {
  const { fix } = listFixtures();
  const onOpen = vi.fn();
  const { container } = render(
    <PullRequestRow row={fix} indent={false} selectedPart={rowId(fix)} now={now} onOpen={onOpen} />,
  );
  const title = screen.getByRole("button", { name: fix.title.text });
  const root = container.firstElementChild;
  expect(root?.getAttribute("data-emphasis")).toBe("normal");

  expect(container.querySelector("button button")).toBeNull();
  expect(screen.getByText("Changes requested").closest("[data-selected]")).toBe(root);
  expect(screen.getByText("Replied 2").closest("[data-selected]")).toBe(root);
  fireEvent.click(title);
  fireEvent.click(
    screen.getByRole("button", { name: "mika Changes requested Fix token refresh race 5m ago" }),
  );
  fireEvent.click(screen.getByText("Replied 2"));
  expect(onOpen.mock.calls).toEqual([[fix.url], [fix.actorLines[0].url], [fix.actorLines[1].url]]);
});
test("empty space shares the title button's hover and click target", () => {
  const { fix } = listFixtures();
  const onOpen = vi.fn();
  const onSelect = vi.fn();
  render(
    <PullRequestRow
      row={fix}
      indent={false}
      selectedPart={null}
      now={now}
      onOpen={onOpen}
      onSelect={onSelect}
    />,
  );
  const space = screen.getByRole("button", { name: fix.title.text }).querySelector(".row-target");
  if (!space) throw Error("Missing row target");
  fireEvent.pointerMove(space);
  fireEvent.click(space);
  expect(onSelect.mock.calls).toEqual([[rowId(fix)]]);
  expect(onOpen.mock.calls).toEqual([[fix.url]]);
});

test("draws quiet grouped rows, dimmed team rows and standalone sequences as supplied", () => {
  const { rotate, team, wire } = listFixtures();
  const props = { onOpen: vi.fn(), now, selectedPart: null };
  const { container, rerender } = render(<PullRequestRow {...props} row={rotate} indent />);
  expect(container.firstElementChild?.getAttribute("data-emphasis")).toBe("quiet");
  expect(container.querySelector('[data-slot="indent"]')).toBeTruthy();
  expect(screen.getByText("2").dataset.slot).toBe("badge");
  rerender(<PullRequestRow {...props} row={team} indent={false} />);
  expect(container.firstElementChild?.getAttribute("data-emphasis")).toBe("dimmed");
  expect(screen.getByText("Review requested from your team")).toBeTruthy();
  rerender(
    <PullRequestRow
      {...props}
      row={{ ...wire, actorLines: [] }}
      indent={false}
      selectedPart={rowId(wire)}
    />,
  );
  expect(screen.getByText("3/3")).toBeTruthy();
  expect(container.querySelector('[data-slot="indent"]')).toBeNull();
});
test("selects the line with a soft row fill and opens only the failed check", () => {
  const { blocked } = listFixtures();
  const id = rowId(blocked);
  const props = { row: blocked, indent: true, now, onOpen: vi.fn() };
  const { container, rerender } = render(
    <PullRequestRow {...props} selectedPart={actorId(id, blocked.actorLines[0])} />,
  );
  const root = container.firstElementChild;
  expect(root?.hasAttribute("data-line-selected")).toBe(true);
  expect(root?.hasAttribute("data-selected")).toBe(false);
  expect(screen.getByRole("button", { name: /sora Approved/ }).hasAttribute("data-selected")).toBe(
    true,
  );
  rerender(<PullRequestRow {...props} selectedPart={statusId(id)} />);
  const status = screen.getByRole("button", { name: /Checks failed/ });
  expect(status.hasAttribute("data-selected")).toBe(true);
  fireEvent.click(status);
  expect(props.onOpen.mock.calls).toEqual([[blocked.statusLine?.url]]);
  rerender(<PullRequestRow {...props} selectedPart={id} />);
  expect(status.hasAttribute("data-selected")).toBe(false);
  expect(root?.hasAttribute("data-selected")).toBe(true);
  expect(container.querySelector('[data-slot="indent"]')).toBeTruthy();
});

test("keeps a dimmed row at full opacity when it or its actor line is selected", () => {
  const { team } = listFixtures();
  const id = rowId(team);
  const props = { row: team, indent: false, now, onOpen: vi.fn() };
  const { container, rerender } = render(<PullRequestRow {...props} selectedPart={id} />);
  expect(container.firstElementChild?.getAttribute("data-emphasis")).toBe("dimmed");
  expect(container.firstElementChild?.hasAttribute("data-selected")).toBe(true);
  rerender(<PullRequestRow {...props} selectedPart={actorId(id, team.actorLines[0])} />);
  expect(container.firstElementChild?.getAttribute("data-emphasis")).toBe("dimmed");
  expect(container.firstElementChild?.hasAttribute("data-line-selected")).toBe(true);
});

test("draws authorship, new activity and muted marks only where supplied", () => {
  const { fix, rotate, wire } = listFixtures();
  const props = { onOpen: vi.fn(), now, selectedPart: null, indent: false };
  const muted = { name: "Muted (no notifications, not counted)" };
  const activity = { name: "New activity" };
  const { rerender } = render(<PullRequestRow {...props} row={fix} />);
  expect(screen.getByText("yours").parentElement).toBe(
    screen.getByText(fix.reference.text).parentElement,
  );
  expect(screen.getByText("·").getAttribute("aria-hidden")).toBe("true");
  expect(screen.getByRole("img", activity)).toBeTruthy();
  expect(screen.queryByRole("img", muted)).toBeNull();
  rerender(<PullRequestRow {...props} row={rotate} />);
  expect(screen.getByRole("img", muted)).toBeTruthy();
  expect(screen.queryByRole("img", activity)).toBeNull();
  rerender(<PullRequestRow {...props} row={wire} />);
  expect(screen.queryByText("yours")).toBeNull();
  expect(screen.queryByText("·")).toBeNull();
  expect(screen.queryByRole("img", muted)).toBeNull();
  expect(screen.queryByRole("img", activity)).toBeNull();
});

test("highlights the supplied matches in the title and reference", () => {
  const entry = listFixtures().retry.forYou.sections[1].entries[0];
  if (entry.kind !== "row") throw Error("Expected a row");
  const { row } = entry;
  row.reference.ranges = [{ start: 5, end: 8 }];
  const { container } = render(
    <PullRequestRow row={row} indent={false} selectedPart={null} now={now} onOpen={vi.fn()} />,
  );
  expect(Array.from(container.querySelectorAll("mark"), (m) => m.textContent)).toEqual([
    "retry",
    "api",
  ]);
});

test("opens the shared approvers line at its own URL", () => {
  const { ready } = listFixtures();
  const line = ready.actorLines[0];
  line.url = `${ready.url}#reviews`;
  const onOpen = vi.fn();
  render(
    <PullRequestRow row={ready} indent={false} selectedPart={null} now={now} onOpen={onOpen} />,
  );
  fireEvent.click(screen.getByRole("button", { name: /mika, ken Approved/ }));
  expect(onOpen.mock.calls).toEqual([[line.url]]);
});
