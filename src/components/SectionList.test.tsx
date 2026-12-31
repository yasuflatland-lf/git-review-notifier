import { fireEvent, render, screen } from "@testing-library/react";
import * as fc from "fast-check";
import { expect, test, vi } from "vitest";
import type { DisplayTreeDto } from "@/ipc/generated/DisplayTreeDto";
import { displayTree } from "@/testing/listArbitraries";
import { listFixtures, now } from "@/testing/listFixtures";
import { actorId, repositoryName, rowId, statusId } from "./rowIds";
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
  const tree = { ...listFixtures().retry.forYou, watching: [] };
  tree.toDo[1].collapsed = true;
  const entry = tree.toDo[0].entries[0];
  if (entry.kind !== "group") throw Error("Expected a group");
  entry.group.collapsed = true;
  entry.group.label = "PLA";
  const ids = selectableIds(tree);
  expect(ids).toEqual([
    "category:toDo:review",
    "group:category:toDo:review:PLA-482",
    "category:toDo:approved",
  ]);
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
  const section = tree.toDo[0].key;
  expect(onToggle.mock.calls).toEqual([
    [{ kind: "section", section }],
    [{ kind: "group", section, group: "PLA-482" }],
  ]);
});

function sectionsWithIds(tree: DisplayTreeDto) {
  return (["toDo", "watching"] as const).flatMap((tab) =>
    tree[tab].map((section) => {
      const { key } = section;
      const id =
        key.kind === "category"
          ? `category:${tab}:${key.category}`
          : `repository:${tab}:${repositoryName(key.repository)}`;
      return { section, id };
    }),
  );
}

function rows(tree: DisplayTreeDto, visibleOnly: boolean) {
  return [...tree.toDo, ...tree.watching].flatMap((section) => {
    if (visibleOnly && section.collapsed) return [];
    return section.entries.flatMap((entry) => {
      if (entry.kind === "row") return [entry.row];
      return visibleOnly && entry.group.collapsed ? [] : entry.group.rows;
    });
  });
}

function visibleRowIds(tree: DisplayTreeDto) {
  return rows(tree, true).flatMap((row) => {
    const id = rowId(row);
    const ids = [id, ...row.actorLines.map((line) => actorId(id, line))];
    if (row.statusLine) ids.push(statusId(id));
    return ids;
  });
}

test("selectable ids are unique", () => {
  return fc.assert(
    fc.property(displayTree(), (tree) => {
      const ids = selectableIds(tree);
      expect(new Set(ids).size).toBe(ids.length);
    }),
  );
});

test("counts only visible headings, rows, actor lines and status lines", () => {
  return fc.assert(
    fc.property(displayTree(), (tree) => {
      const ids = selectableIds(tree);
      const sections = [...tree.toDo, ...tree.watching];
      let groups = 0;
      for (const section of sections) {
        if (!section.collapsed)
          groups += section.entries.filter((entry) => entry.kind === "group").length;
      }
      const expected = visibleRowIds(tree);
      expect(
        ids.filter((id) => id.startsWith("category:") || id.startsWith("repository:")),
      ).toHaveLength(sections.length);
      expect(ids.filter((id) => id.startsWith("group:"))).toHaveLength(groups);
      expect(ids.filter((id) => id.startsWith("pr:")).sort()).toEqual(expected.sort());
      expect(ids).toHaveLength(sections.length + groups + expected.length);
    }),
  );
});

test("keeps section order and puts actor lines then status immediately after each row", () => {
  return fc.assert(
    fc.property(displayTree(), (tree) => {
      const ids = selectableIds(tree);
      const headings = sectionsWithIds(tree).map(({ id }) => id);
      expect(
        ids.filter((id) => id.startsWith("category:") || id.startsWith("repository:")),
      ).toEqual(headings);
      for (const row of rows(tree, true)) {
        const id = rowId(row);
        const index = ids.indexOf(id);
        expect(index).toBeGreaterThanOrEqual(0);
        const lines = row.actorLines.map((line) => actorId(id, line));
        if (row.statusLine) lines.push(statusId(id));
        expect(ids.slice(index + 1, index + 1 + lines.length)).toEqual(lines);
      }
    }),
  );
});

test("reversing every row's actor lines preserves the set of ids", () => {
  return fc.assert(
    fc.property(displayTree(), (tree) => {
      const before = new Set(visibleRowIds(tree));
      for (const { section, id } of sectionsWithIds(tree)) {
        before.add(id);
        if (section.collapsed) continue;
        for (const entry of section.entries) {
          if (entry.kind === "group") before.add(`group:${id}:${entry.group.key}`);
        }
      }
      const reversed = structuredClone(tree);
      for (const row of rows(reversed, false)) row.actorLines.reverse();
      expect(new Set(selectableIds(reversed))).toEqual(before);
    }),
  );
});

test.each([
  [
    "forYou",
    [
      "Reply or fix 2",
      "Review 3",
      "Approved 2",
      "Review 2",
      "Approved 1",
      "Replies to your review 1",
      "Team requests 1",
    ],
  ],
  [
    "byRepository",
    [
      "acme/platform 4",
      "acme/api 3",
      "acme/api 3",
      "acme/web Muted (no notifications, not counted) 2",
    ],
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
    expect(screen.getAllByRole("heading", { level: 2, name })).toContain(headings[index]);
  });
});

test("highlights the selected section, group, row, actor or status in the tree", () => {
  const { retry } = listFixtures();
  const tree = { ...retry.forYou, watching: [] };
  const ids = selectableIds(tree);
  const [section, group, row, actor] = ids;
  const status = ids[ids.length - 1];
  const props = { tree, onSelect: vi.fn(), onToggle: vi.fn(), onOpen: vi.fn(), now };
  const { rerender } = render(<SectionList {...props} selectedId={section} />);
  const button = (name: string | RegExp) => screen.getByRole("button", { name });
  expect(button("Review 2").hasAttribute("data-selected")).toBe(true);
  rerender(<SectionList {...props} selectedId={group} />);
  expect(button("PLA-482 2 acme/platform").hasAttribute("data-selected")).toBe(true);
  rerender(<SectionList {...props} selectedId={row} />);
  expect(button("Wire retry into webhook sender").closest("[data-selected]")).not.toBeNull();
  rerender(<SectionList {...props} selectedId={actor} />);
  expect(button(/sora Review requested Wire/).hasAttribute("data-selected")).toBe(true);
  rerender(<SectionList {...props} selectedId={status} />);
  expect(button(/Ready to merge/).hasAttribute("data-selected")).toBe(true);
});

test("a Reply or fix row without actors selects and opens its failed check", () => {
  const { trees, failing } = listFixtures();
  const tree = trees.forYou;
  const ids = selectableIds(tree);
  const id = rowId(failing);
  expect(failing.actorLines).toEqual([]);
  expect(ids[ids.indexOf(id) + 1]).toBe(statusId(id));
  const onOpen = vi.fn();
  render(
    <SectionList
      tree={tree}
      selectedId={statusId(id)}
      onSelect={vi.fn()}
      onToggle={vi.fn()}
      onOpen={onOpen}
      now={now}
    />,
  );
  fireEvent.click(screen.getByText("integration"));
  expect(onOpen).toHaveBeenCalledWith(failing.statusLine?.url);
});
