import { fireEvent, render, screen } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { listFixtures, now, referenceText } from "@/testing/listFixtures";
import { selection, selectionFill, selectionRing } from "./listStyles";
import { PullRequestRow } from "./PullRequestRow";
import { actorId, detailIds, referenceId, rowId, statusId } from "./rowIds";

test("a closed row shows its summary and opens the summary's target", () => {
  const { fix } = listFixtures();
  const onOpen = vi.fn();
  render(<PullRequestRow row={fix} indent={false} selectedPart={null} now={now} onOpen={onOpen} />);
  expect(screen.queryByText("api")).toBeNull();
  expect(screen.queryByText("ken")).toBeNull();
  fireEvent.click(
    screen.getByRole("button", {
      name: "Fix token refresh race Changes requested mika +1 5m New activity",
    }),
  );
  expect(onOpen.mock.calls).toEqual([[fix.summary?.url]]);
});

test("only the contents of a closed, unselected row fade, keeping the title button's name", () => {
  const { fix } = listFixtures();
  const row = { ...fix, showReference: true };
  const props = { row, indent: true, selectedPart: null, now, onOpen: vi.fn() };
  const { container, rerender } = render(<PullRequestRow {...props} />);
  const faded = () => container.querySelector(".row-faded");
  const name = `Fix token refresh race Changes requested mika +1 5m New activity ${referenceText(row.reference)} yours`;
  expect(screen.getByRole("button", { name })).toBeTruthy();
  expect(faded()).toBeNull();

  rerender(<PullRequestRow {...props} faded />);
  const contents = faded();
  expect(contents).toBeTruthy();
  expect(contents?.parentElement?.classList).toContain("row-card");
  expect(screen.getByRole("button", { name }).closest(".row-faded")).toBe(contents);
  expect(screen.getByRole("button", { name: /^Details of/ }).closest(".row-faded")).toBe(contents);
  expect(screen.getByText("Changes requested").closest(".row-faded")).toBe(contents);
  expect(screen.getByText("api").closest(".row-faded")).toBe(contents);

  rerender(<PullRequestRow {...props} faded selectedPart={rowId(row)} />);
  expect(faded()).toBeNull();
  rerender(<PullRequestRow {...props} faded open />);
  expect(faded()).toBeNull();
});

test("an open row shows the details, each with its own target", () => {
  const { blocked } = listFixtures();
  const onOpen = vi.fn();
  render(
    <PullRequestRow
      row={blocked}
      open
      indent={false}
      selectedPart={null}
      now={now}
      onOpen={onOpen}
    />,
  );
  fireEvent.click(
    screen.getByRole("button", { name: `${referenceText(blocked.reference)} yours` }),
  );
  fireEvent.click(screen.getByRole("button", { name: /^sora Approved/ }));
  fireEvent.click(screen.getByRole("button", { name: /unit-test, lint/ }));
  expect(onOpen.mock.calls).toEqual([
    [blocked.url],
    [blocked.actorLines[0].url],
    [blocked.statusLine?.url],
  ]);
});

test("the triangle reports the row and its state without opening it", () => {
  const { fix } = listFixtures();
  const props = {
    row: fix,
    indent: false,
    selectedPart: null,
    now,
    onOpen: vi.fn(),
    onToggleDetails: vi.fn(),
  };
  const { rerender } = render(<PullRequestRow {...props} />);
  const triangle = screen.getByRole("button", { name: "Details of Fix token refresh race" });
  expect(triangle.classList.contains("text-row-tertiary-text")).toBe(true);
  expect(triangle.getAttribute("aria-expanded")).toBe("false");
  expect(triangle.querySelector("svg")?.classList).toContain("stroke-badge-icon");
  const title = screen.getByText(fix.title.text);
  expect(title.classList.contains("line-clamp-1")).toBe(true);
  expect(title.closest(".min-h-55")).toBeTruthy();
  fireEvent.click(triangle);
  expect(props.onToggleDetails.mock.calls).toEqual([[rowId(fix)]]);
  expect(props.onOpen).not.toHaveBeenCalled();
  rerender(<PullRequestRow {...props} open />);
  expect(triangle.getAttribute("aria-expanded")).toBe("true");
  expect(title.classList.contains("line-clamp-1")).toBe(false);
});

test("a preview row opens the pull request and has no disclosure", () => {
  const { wire } = listFixtures();
  const onOpen = vi.fn();
  render(
    <PullRequestRow
      row={{ ...wire, summary: null, actorLines: [] }}
      indent={false}
      selectedPart={null}
      now={now}
      onOpen={onOpen}
    />,
  );
  expect(screen.getByRole("button").hasAttribute("aria-expanded")).toBe(false);
  expect(screen.getByText(referenceText(wire.reference)).classList).toContain(
    "text-row-secondary-text",
  );
  fireEvent.click(screen.getByRole("button"));
  expect(onOpen.mock.calls).toEqual([[wire.url]]);
});

test("keeps the selected summary separate from both actor buttons", () => {
  const { fix } = listFixtures();
  const onOpen = vi.fn();
  const { container } = render(
    <PullRequestRow
      row={fix}
      open
      indent={false}
      selectedPart={rowId(fix)}
      now={now}
      onOpen={onOpen}
    />,
  );
  const title = screen.getByRole("button", { name: /^Fix token refresh race/ });
  const root = title.closest("[data-selected]");

  expect(container.querySelector("button button")).toBeNull();
  expect(root).toBeTruthy();
  const [summary, actor] = screen.getAllByText("Changes requested");
  const tags = container.querySelectorAll('[data-slot="tag"]');
  expect(tags).toHaveLength(2);
  for (const tag of tags) expect(tag.closest("[hidden]")).toBeTruthy();
  const reference = screen.getByRole("button", { name: "acme/api #1412 yours" });
  expect(root?.classList).not.toContain("min-h-55");
  expect(root?.nextElementSibling).toBe(reference.parentElement);
  expect(reference.classList).toContain("py-1");
  expect(reference.parentElement?.nextElementSibling?.classList).toContain("pt-8");
  expect(reference.parentElement?.nextElementSibling?.firstElementChild).toBe(
    actor.closest("button"),
  );
  expect(summary.closest("[data-selected]")).toBe(root);
  expect(actor.closest("[data-selected]")).toBeNull();
  expect(screen.getByText("Replied 2").closest("[data-selected]")).toBeNull();
  fireEvent.click(title);
  fireEvent.click(
    screen.getByRole("button", { name: "mika Changes requested Fix token refresh race 5m" }),
  );
  fireEvent.click(screen.getByText("Replied 2"));
  expect(onOpen.mock.calls).toEqual([
    [fix.summary?.url],
    [fix.actorLines[0].url],
    [fix.actorLines[1].url],
  ]);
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
  const space = screen
    .getByRole("button", { name: /^Fix token refresh race/ })
    .querySelector(".row-target");
  if (!space) throw Error("Missing row target");
  fireEvent.pointerMove(space);
  fireEvent.click(space);
  expect(onSelect.mock.calls).toEqual([[rowId(fix)]]);
  expect(onOpen.mock.calls).toEqual([[fix.summary?.url]]);
});

test("centers the sequence on the first title line", () => {
  const { wire } = listFixtures();
  const props = { onOpen: vi.fn(), now, selectedPart: null };
  render(<PullRequestRow {...props} row={wire} indent={false} />);
  const sequence = screen.getByText("3/3");
  expect(sequence.classList).toContain("h-21");
  expect(sequence.classList).toContain("items-center");
});

test("draws grouped rows, team rows and standalone sequences as supplied", () => {
  const { rotate, team, wire } = listFixtures();
  const props = { onOpen: vi.fn(), now, selectedPart: null };
  const { container, rerender } = render(<PullRequestRow {...props} row={rotate} indent />);
  expect(container.querySelector('[data-slot="indent"]')).toBeTruthy();
  expect(screen.getByText("2").dataset.slot).toBe("badge");
  rerender(<PullRequestRow {...props} row={team} indent={false} />);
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
  const props = { open: true, row: blocked, indent: true, now, onOpen: vi.fn() };
  const { container, rerender } = render(
    <PullRequestRow {...props} selectedPart={actorId(id, blocked.actorLines[0])} />,
  );
  const root = container.firstElementChild;
  expect(root?.classList.contains("bg-row-soft-bg")).toBe(true);
  expect(root?.hasAttribute("data-selected")).toBe(false);
  expect(screen.getByRole("button", { name: /sora Approved/ }).hasAttribute("data-selected")).toBe(
    true,
  );
  rerender(<PullRequestRow {...props} selectedPart={statusId(id)} />);
  const status = screen.getByRole("button", { name: /unit-test, lint/ });
  expect(status.hasAttribute("data-selected")).toBe(true);
  fireEvent.click(status);
  expect(props.onOpen.mock.calls).toEqual([[blocked.statusLine?.url]]);
  rerender(<PullRequestRow {...props} selectedPart={id} />);
  expect(status.hasAttribute("data-selected")).toBe(false);
  expect(screen.getByText(blocked.title.text).closest("[data-selected]")).toBeTruthy();
  expect(container.querySelector('[data-slot="indent"]')).toBeTruthy();
});

const cardRing = (container: HTMLElement) => container.querySelector('[data-slot="card-ring"]');
const selectedTitle = (text: string) => screen.getByText(text).closest("[data-selected]");

test("a ring surrounds the open card while its title or a detail is selected", () => {
  const { blocked } = listFixtures();
  const onSelect = vi.fn();
  const props = { open: true, row: blocked, indent: true, now, onOpen: vi.fn(), onSelect };
  const { container, rerender } = render(
    <PullRequestRow {...props} selectedPart={rowId(blocked)} />,
  );
  const ring = cardRing(container);
  expect(ring).toBe(container.firstElementChild?.lastElementChild);
  expect(ring?.getAttribute("aria-hidden")).toBe("true");
  expect(ring?.classList).toContain("row-target");
  expect(ring?.classList).toContain("pointer-events-none");
  expect(ring?.className).toContain(selectionRing);
  const title = selectedTitle(blocked.title.text);
  expect(title?.classList).toContain(selectionFill);
  for (const token of selectionRing.split(" ")) expect(title?.classList).not.toContain(token);

  for (const part of detailIds(blocked)) {
    rerender(<PullRequestRow {...props} selectedPart={part} />);
    expect(cardRing(container), part).toBeTruthy();
    const detail = container.querySelector("button[data-selected]");
    if (!detail) throw Error(`Missing selected detail ${part}`);
    expect(detail.className, part).toContain(selection);
    fireEvent.pointerMove(detail);
    expect(onSelect).toHaveBeenLastCalledWith(part);
  }
});

test("only an open row that holds the selection has the card ring", () => {
  const { blocked } = listFixtures();
  const row = { ...blocked, pullRequest: { ...blocked.pullRequest, number: 1 } };
  const other = { ...blocked, pullRequest: { ...blocked.pullRequest, number: 12 } };
  const id = rowId(row);
  const props = { row, indent: false, now, onOpen: vi.fn() };
  const { container, rerender } = render(<PullRequestRow {...props} open selectedPart={null} />);
  expect(cardRing(container)).toBeNull();
  rerender(<PullRequestRow {...props} open selectedPart={rowId(other)} />);
  expect(cardRing(container)).toBeNull();
  rerender(<PullRequestRow {...props} selectedPart={id} />);
  expect(cardRing(container)).toBeNull();
  expect(selectedTitle(row.title.text)?.className).toContain(selection);
  rerender(<PullRequestRow {...props} row={{ ...row, summary: null }} open selectedPart={id} />);
  expect(cardRing(container)).toBeNull();
  expect(selectedTitle(row.title.text)?.className).toContain(selection);
});

test("selects a team request or its actor line", () => {
  const { team } = listFixtures();
  const id = rowId(team);
  const props = { open: true, row: team, indent: false, now, onOpen: vi.fn() };
  const { rerender } = render(<PullRequestRow {...props} selectedPart={id} />);
  expect(screen.getByText(team.title.text).closest("[data-selected]")).toBeTruthy();
  rerender(<PullRequestRow {...props} selectedPart={actorId(id, team.actorLines[0])} />);
  expect(
    screen
      .getByRole("button", { name: /^yuto Review requested from your team/ })
      .hasAttribute("data-selected"),
  ).toBe(true);
});

test("draws authorship, new activity and muted marks only where supplied", () => {
  const { fix, rotate, wire } = listFixtures();
  const props = { onOpen: vi.fn(), now, open: true, selectedPart: null, indent: false };
  const muted = { name: "Muted (no notifications, not counted)" };
  const activity = { name: "New activity" };
  const { rerender } = render(<PullRequestRow {...props} row={fix} />);
  expect(screen.getByText("yours").parentElement).toBe(
    screen.getByText("api").closest(".wrap-anywhere")?.parentElement,
  );
  expect(screen.getByText("·").getAttribute("aria-hidden")).toBe("true");
  expect(screen.getByRole("img", activity)).toBeTruthy();
  expect(screen.queryByRole("img", muted)).toBeNull();
  rerender(<PullRequestRow {...props} row={rotate} />);
  expect(screen.getByRole("img", muted).classList).toContain("stroke-badge-icon");
  expect(screen.queryByRole("img", activity)).toBeNull();
  rerender(<PullRequestRow {...props} row={wire} />);
  expect(screen.queryByText("yours")).toBeNull();
  expect(screen.queryByText("·")).toBeNull();
  expect(screen.queryByRole("img", muted)).toBeNull();
  expect(screen.queryByRole("img", activity)).toBeNull();
});

test("highlights the supplied matches in the title and reference", () => {
  const entry = listFixtures().retry.forYou.toDo[1].entries[0];
  if (entry.kind !== "row") throw Error("Expected a row");
  const { row } = entry;
  if (!row.reference.repository) throw Error("Expected a repository");
  row.reference.repository.owner.ranges = [{ start: 0, end: 4 }];
  row.reference.repository.name.ranges = [{ start: 0, end: 3 }];
  const { container } = render(
    <PullRequestRow
      open
      row={row}
      indent={false}
      selectedPart={referenceId(rowId(row))}
      now={now}
      onOpen={vi.fn()}
    />,
  );
  expect(Array.from(container.querySelectorAll("mark"), (m) => m.textContent)).toEqual([
    "retry",
    "acme",
    "api",
  ]);
  const reference = container.querySelector("button[data-selected]");
  expect(reference?.querySelectorAll("mark")).toHaveLength(2);
  expect(reference?.querySelector(".wrap-anywhere")?.classList).toContain(
    "[&_mark]:text-row-secondary-text",
  );
});

test("opens the shared approvers line at its own URL", () => {
  const { ready } = listFixtures();
  const line = ready.actorLines[0];
  line.url = `${ready.url}#reviews`;
  const onOpen = vi.fn();
  render(
    <PullRequestRow
      open
      row={ready}
      indent={false}
      selectedPart={null}
      now={now}
      onOpen={onOpen}
    />,
  );
  fireEvent.click(screen.getByRole("button", { name: /mika, ken Approved/ }));
  expect(onOpen.mock.calls).toEqual([[line.url]]);
});

test("a flagged reference wraps below the summary and appears once when open", () => {
  const row = { ...listFixtures().fix, showReference: true };
  const props = { row, indent: false, selectedPart: null, now, onOpen: vi.fn() };
  const { rerender } = render(<PullRequestRow {...props} />);
  function checkTone() {
    const name = screen.getByText("api");
    expect(name.classList).toContain("text-row-secondary-text");
    expect(name.parentElement?.textContent).toBe(referenceText(row.reference));
    expect(name.parentElement?.classList).toContain("wrap-anywhere");
    for (const part of [name.parentElement, screen.getByText("·"), screen.getByText("yours")]) {
      expect(part?.classList).toContain("text-row-tertiary-text");
    }
  }
  checkTone();
  expect(screen.getByRole("button", { name: /^Fix token.*acme\/api #1412 yours/ })).toBeTruthy();
  rerender(<PullRequestRow {...props} open />);
  checkTone();
  expect(screen.getByRole("button", { name: "acme/api #1412 yours" })).toBeTruthy();
});

test("one blocker mark names all blockers without check names", () => {
  const { fix } = listFixtures();
  if (!fix.summary) throw Error("Missing summary");
  fix.summary.blockers = [{ kind: "conflict" }, { kind: "failedChecks", names: ["lint"], more: 0 }];
  render(
    <PullRequestRow row={fix} indent={false} selectedPart={null} now={now} onOpen={vi.fn()} />,
  );
  const icon = screen.getByRole("img", { name: "Conflicts · Checks failed" });
  expect(icon.classList.contains("shrink-0")).toBe(true);
  expect(icon.classList.contains("size-badge-icon")).toBe(true);
  expect(icon.classList).toContain("stroke-badge-icon");
  expect(icon.parentElement?.classList).toContain("[&>svg]:stroke-badge-icon");
  expect(
    screen.getByRole("button", { name: /mika \+1 Conflicts · Checks failed 5m/ }),
  ).toBeTruthy();
});

test("only a panel title wraps when highlighted on a closed row", () => {
  const { fix } = listFixtures();
  const row = { ...fix, title: { ...fix.title, ranges: [{ start: 10, end: 17 }] } };
  const props = { indent: false, selectedPart: null, now, onOpen: vi.fn() };
  const { rerender } = render(<PullRequestRow {...props} row={row} />);
  const title = screen.getByText("refresh").closest(".wrap-anywhere");
  const dot = screen.getByRole("img", { name: "New activity" });
  const time = screen.getByText("5m", { selector: "time" });
  expect(dot.nextElementSibling).toBe(time);
  expect(time.parentElement?.parentElement).toBe(title?.closest("button")?.parentElement);
  expect(time.parentElement?.classList).toContain("h-21");
  expect(title?.classList.contains("line-clamp-1")).toBe(false);
  rerender(<PullRequestRow {...props} row={{ ...row, summary: null }} />);
  expect(screen.getByText("refresh").closest(".line-clamp-1")).toBeTruthy();
  expect(screen.queryByRole("img", { name: "New activity" })).toBeNull();
  expect(document.querySelector("time")).toBeNull();
});

test("the title names the sequence and all marks in reading order", () => {
  const { fix } = listFixtures();
  if (!fix.summary) throw Error("Missing summary");
  const row = {
    ...fix,
    sequence: { position: 2, length: 3 },
    muted: true,
    newActivity: true,
    showReference: true,
    summary: { ...fix.summary, blockers: [{ kind: "conflict" as const }] },
  };
  const props = { row, indent: false, selectedPart: null, now, onOpen: vi.fn() };
  const { rerender } = render(<PullRequestRow {...props} />);
  const name =
    "2/3 Fix token refresh race Changes requested mika +1 Conflicts Muted (no notifications, not counted) 5m New activity acme/api #1412 yours";
  expect(screen.getByRole("button", { name })).toBeTruthy();
  const closedMark = screen.getByRole("img", { name: /^Muted/ });
  expect(closedMark.parentElement?.classList).toContain("text-row-secondary-text");
  const mutedId = closedMark.id;
  rerender(<PullRequestRow {...props} open />);
  expect(screen.getByRole("button", { name: name.replace(" Conflicts", "") })).toBeTruthy();
  const reference = screen.getByRole("button", { name: "acme/api #1412 yours" });
  expect(document.querySelectorAll(`[id="${mutedId}"]`)).toHaveLength(1);
  const openMark = document.getElementById(mutedId);
  expect(reference.nextElementSibling).toBe(openMark);
  expect(openMark?.parentElement?.classList).toContain("text-row-secondary-text");
  rerender(<PullRequestRow {...props} />);
  expect(screen.getByRole("button", { name })).toBeTruthy();
  expect(screen.getByText("Changes requested").closest("[hidden]")).toBeNull();
  rerender(<PullRequestRow {...props} row={{ ...row, summary: null }} />);
  expect(screen.getByRole("button", { name: fix.title.text })).toBeTruthy();
});
