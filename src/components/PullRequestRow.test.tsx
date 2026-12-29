import { fireEvent, render, screen } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { listFixtures, now } from "./listFixtures";
import { PullRequestRow } from "./PullRequestRow";
import { actorId, rowId, statusId } from "./rowIds";

test("keeps the title and line buttons separate and uses the selected badge colors", () => {
  const { fix } = listFixtures();
  const onOpen = vi.fn();
  const { container } = render(
    <PullRequestRow
      row={fix}
      emphasis={fix.emphasis}
      indent={false}
      selectedPart={rowId(fix)}
      now={now}
      onOpen={onOpen}
    />,
  );
  const title = screen.getByRole("button", { name: fix.title.text });
  expect(title.className).toContain("font-semibold");

  expect(container.querySelector("button button")).toBeNull();
  expect(screen.getByText("Changes requested").className).toContain(
    "bg-action-badge-selected-changes-requested-bg",
  );
  expect(screen.getByText("Replied 2").className).toContain("text-action-badge-selected-text");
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
      emphasis={fix.emphasis}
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
  const { container, rerender } = render(
    <PullRequestRow {...props} row={rotate} emphasis={rotate.emphasis} indent />,
  );
  expect(screen.getByRole("button", { name: rotate.title.text }).className).toContain(
    "text-row-secondary-text",
  );
  expect(container.querySelector(".bg-panel-separator")).toBeTruthy();
  rerender(<PullRequestRow {...props} row={team} emphasis={team.emphasis} indent={false} />);
  expect(container.firstElementChild?.className).toContain("opacity-62");
  expect(screen.getByText("Review requested from your team")).toBeTruthy();
  rerender(
    <PullRequestRow
      {...props}
      row={{ ...wire, actorLines: [] }}
      emphasis={wire.emphasis}
      indent={false}
      selectedPart={rowId(wire)}
    />,
  );
  expect(screen.getByText("3/3")).toBeTruthy();
  expect(container.querySelector(".bg-panel-separator")).toBeNull();
});
test("selects the line with a soft row fill and opens only the failed check", () => {
  const { blocked } = listFixtures();
  const id = rowId(blocked);
  const props = { row: blocked, emphasis: blocked.emphasis, indent: true, now, onOpen: vi.fn() };
  const { container, rerender } = render(
    <PullRequestRow {...props} selectedPart={actorId(id, blocked.actorLines[0])} />,
  );
  expect(container.firstElementChild?.className).toContain("bg-row-soft-bg");
  expect(screen.getByRole("button", { name: /sora Approved/ }).className).toContain(
    "bg-row-selected-bg",
  );
  rerender(<PullRequestRow {...props} selectedPart={statusId(id)} />);
  const status = screen.getByRole("button", { name: /Checks failed/ });
  expect(status.className).toContain("bg-row-selected-bg");
  fireEvent.click(status);
  expect(props.onOpen.mock.calls).toEqual([[blocked.statusLine?.url]]);
  rerender(<PullRequestRow {...props} selectedPart={id} />);
  expect(status.className).toContain("bg-status-line-selected-bg");
  expect(status.className).toContain("inset-ring-status-line-selected-ring");
  expect(container.querySelector(".bg-row-selection-ring")).toBeTruthy();
});
