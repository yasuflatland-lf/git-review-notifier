import { fireEvent, render, screen } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { listFixtures, now } from "./listFixtures";
import { SectionList, selectableIds } from "./SectionList";

test.each(["forYou", "byRepository"] as const)(
  "selects every button once in display order in %s",
  (view) => {
    const tree = listFixtures().trees[view];
    const onSelect = vi.fn();
    render(
      <SectionList
        tree={tree}
        selectedId={null}
        onSelect={onSelect}
        onToggle={vi.fn()}
        onOpen={vi.fn()}
        now={now}
      />,
    );
    const ids = selectableIds(tree);
    expect(new Set(ids).size).toBe(ids.length);
    for (const button of screen.getAllByRole("button")) fireEvent.pointerMove(button);
    expect(onSelect.mock.calls.flat()).toEqual(ids);
  },
);
test("skips collapsed children and toggles by key, even with a different display label", () => {
  const tree = listFixtures().retry.forYou;
  tree.sections[1].collapsed = true;
  const entry = tree.sections[0].entries[0];
  if (entry.kind !== "group") throw Error("Expected a group");
  entry.group.collapsed = true;
  entry.group.label = "PLA";
  const ids = selectableIds(tree);
  expect(ids).toEqual(["category:review", "group:category:review:PLA-482", "category:approved"]);
  const onToggle = vi.fn();
  render(
    <SectionList
      tree={tree}
      selectedId={ids[1]}
      onSelect={vi.fn()}
      onToggle={onToggle}
      onOpen={vi.fn()}
      now={now}
    />,
  );
  expect(screen.getAllByRole("button")).toHaveLength(3);
  fireEvent.click(screen.getByRole("button", { name: "Review 2" }));
  fireEvent.click(screen.getByRole("button", { name: "PLA 2 acme/platform" }));
  const section = tree.sections[0].key;
  expect(onToggle.mock.calls).toEqual([
    [{ kind: "section", section }],
    [{ kind: "group", section, group: "PLA-482" }],
  ]);
});
test("preserves actor and approval ids across reordering, filtering and changed approvers", () => {
  const { trees, retry, fix, ready } = listFixtures();
  const before = selectableIds(trees.forYou);
  expect(before.slice(1, 4)).toEqual([
    "pr:github.com/acme/api/1412",
    "pr:github.com/acme/api/1412:actor:mika",
    "pr:github.com/acme/api/1412:actor:ken",
  ]);
  fix.actorLines.reverse();
  ready.actorLines[0].actors.reverse();
  expect(selectableIds(trees.forYou).slice(2, 4)).toEqual([before[3], before[2]]);
  const approval = "pr:github.com/acme/api/1398:approval";
  expect(before).toContain(approval);
  expect(selectableIds(retry.byRepository)).toContain(approval);
  expect(selectableIds(retry.forYou).slice(-2)).toEqual([
    approval,
    "pr:github.com/acme/api/1398:status",
  ]);
});

test.each([
  ["forYou", ["Reply or fix 1", "Review 5", "Approved 3", "Team requests 1"]],
  [
    "byRepository",
    ["acme/platform 4", "acme/api 2", "acme/web Muted (no notifications, not counted) 0"],
  ],
] as const)("names the section headings in display order in %s", (view, names) => {
  const tree = listFixtures().trees[view];
  render(
    <SectionList
      tree={tree}
      selectedId={null}
      onSelect={vi.fn()}
      onToggle={vi.fn()}
      onOpen={vi.fn()}
      now={now}
    />,
  );
  const headings = screen.getAllByRole("heading", { level: 2 });
  expect(headings).toHaveLength(names.length);
  names.forEach((name, index) => {
    expect(screen.getByRole("heading", { level: 2, name })).toBe(headings[index]);
  });
});

test("highlights the selected section, group, row, actor or status in the tree", () => {
  const { retry } = listFixtures();
  const tree = retry.forYou;
  const ids = selectableIds(tree);
  const [section, group, row, actor] = ids;
  const status = ids[ids.length - 1];
  const props = { tree, onSelect: vi.fn(), onToggle: vi.fn(), onOpen: vi.fn(), now };
  const { rerender } = render(<SectionList {...props} selectedId={section} />);
  const button = (name: string | RegExp) => screen.getByRole("button", { name });
  expect(button("Review 2").className).toContain("bg-row-selected-bg");
  rerender(<SectionList {...props} selectedId={group} />);
  expect(button("PLA-482 2 acme/platform").className).toContain("bg-row-selected-bg");
  rerender(<SectionList {...props} selectedId={row} />);
  expect(button("Wire retry into webhook sender").closest(".bg-row-selected-bg")).toBeTruthy();
  rerender(<SectionList {...props} selectedId={actor} />);
  expect(button(/sora Review requested Wire/).className).toContain("bg-row-selected-bg");
  rerender(<SectionList {...props} selectedId={status} />);
  expect(button(/Ready to merge/).className).toContain("bg-row-selected-bg");
});
