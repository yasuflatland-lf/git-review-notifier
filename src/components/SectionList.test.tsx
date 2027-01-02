import { fireEvent, render, screen, within } from "@testing-library/react";
import * as fc from "fast-check";
import { expect, test, vi } from "vitest";
import { PanelList } from "@/features/panel/PanelList";
import { createTranslator } from "@/i18n";
import { createFixtures } from "@/ipc/fixtures";
import type { DisplayTreeDto } from "@/ipc/generated/DisplayTreeDto";
import { IpcProvider } from "@/ipc/IpcProvider";
import { MockClient } from "@/ipc/mockClient";
import { displayTree } from "@/testing/listArbitraries";
import { listFixtures, now, referenceText } from "@/testing/listFixtures";
import { actorId, referenceId, repositoryName, rowId, statusId } from "./rowIds";
import { SectionList, selectableIds } from "./SectionList";

function renderTree(tree: DisplayTreeDto, open = true, currentTime = now) {
  const onSelect = vi.fn();
  const { unmount } = render(
    <SectionList
      tree={tree}
      isOpen={() => open}
      onToggleDetails={vi.fn()}
      selectedId={null}
      onSelect={onSelect}
      onToggle={vi.fn()}
      onOpen={vi.fn()}
      now={currentTime}
    />,
  );
  return { onSelect, unmount };
}

test("a row fades at its fade time, while a row without one stays normal", () => {
  const { trees, failing, fix } = listFixtures();
  failing.fadesAt = now;
  fix.fadesAt = null;
  const before = renderTree(trees.forYou, false, now - 1);
  expect(screen.getByText(failing.title.text).closest(".row-faded")).toBeNull();
  before.unmount();
  renderTree(trees.forYou, false);
  expect(screen.getByText(failing.title.text).closest(".row-faded")).not.toBeNull();
  expect(screen.getByText(fix.title.text).closest(".row-faded")).toBeNull();
});

test.each(["forYou", "byRepository"] as const)(
  "only Tighten rate limit is faded in the %s sample",
  (view) => {
    const { trees } = listFixtures();
    renderTree(trees[view], false);
    const faded = document.querySelectorAll(".row-faded");
    expect(faded).toHaveLength(1);
    expect(screen.getByText("Tighten rate limit").closest(".row-faded")).toBe(faded[0]);
  },
);

test("a grouped row fades independently of its heading and siblings", () => {
  const { trees, wire } = listFixtures();
  wire.fadesAt = now;
  renderTree(trees.forYou, false);
  expect(screen.getByText(wire.title.text).closest(".row-faded")).not.toBeNull();
  expect(screen.getByText("PLA-482").closest(".row-faded")).toBeNull();
  expect(screen.getByText("Add retry policy type").closest(".row-faded")).toBeNull();
});

test("moving the pointer over every button selects the selectable ids in order", () => {
  return fc.assert(
    fc.property(displayTree(), (tree) => {
      const { onSelect, unmount } = renderTree(tree);
      try {
        for (const button of screen.queryAllByRole("button")) fireEvent.pointerMove(button);
        const ids = selectableIds(tree, () => true);
        expect(onSelect.mock.calls).toEqual(
          ids.flatMap((id, i) => (ids[i + 1] === referenceId(id) ? [[id], [id]] : [[id]])),
        );
      } finally {
        unmount();
      }
    }),
    { numRuns: 50 },
  );
}, 20_000);

test("each section has one heading, in tree order, named with its label, the muted mark when muted, and its count", () => {
  const t = createTranslator("en");
  const categories = {
    respond: "panel.section.respond",
    approved: "panel.section.approved",
    review: "panel.section.review",
    reviewFollowUp: "panel.section.review_follow_up",
    teamRequest: "panel.section.team_request",
  } as const;
  return fc.assert(
    fc.property(displayTree(), (tree) => {
      const { unmount } = renderTree(tree);
      try {
        const sections = [...tree.toDo, ...tree.watching];
        const headings = screen.queryAllByRole("heading", { level: 2 });
        expect(headings).toHaveLength(sections.length);
        sections.forEach(({ key, muted, count }, index) => {
          const label =
            key.kind === "category"
              ? t(categories[key.category])
              : `${key.repository.owner}/${key.repository.name}`;
          const name = muted ? `${label} ${t("row.muted")} ${count}` : `${label} ${count}`;
          expect(screen.getAllByRole("heading", { level: 2, name })).toContain(headings[index]);
        });
      } finally {
        unmount();
      }
    }),
    { numRuns: 50 },
  );
}, 20_000);

test("skips collapsed children and toggles by key, even with a different display label", () => {
  const tree = { ...listFixtures().retry.forYou, watching: [] };
  tree.toDo[1].collapsed = true;
  const entry = tree.toDo[0].entries[0];
  if (entry.kind !== "group") throw Error("Expected a group");
  entry.group.collapsed = true;
  entry.group.label = "PLA";
  const ids = selectableIds(tree, () => true);
  expect(ids).toEqual([
    "category:toDo:review",
    "group:category:toDo:review:PLA-482",
    "category:toDo:approved",
  ]);
  const onToggle = vi.fn();
  render(
    <SectionList
      tree={tree}
      isOpen={() => true}
      onToggleDetails={vi.fn()}
      selectedId={ids[1]}
      onSelect={vi.fn()}
      onToggle={onToggle}
      onOpen={vi.fn()}
      now={now}
    />,
  );
  expect(screen.getAllByRole("button")).toHaveLength(3);
  fireEvent.click(screen.getByRole("button", { name: "Review 2" }));
  const group = screen.getByRole("button", { name: "0 of 3 reviewed PLA 2 PRs acme/platform" });
  within(group).getByRole("img", { name: "0 of 3 reviewed" });
  fireEvent.click(group);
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
    if (!row.summary) return [id];
    const ids = [id, referenceId(id), ...row.actorLines.map((line) => actorId(id, line))];
    if (row.statusLine) ids.push(statusId(id));
    return ids;
  });
}

test("closed rows keep their place and skip their details", () => {
  const { trees, fix, failing } = listFixtures();
  const ids = selectableIds(trees.forYou, (row) => row === failing);
  expect(ids.slice(1, 5)).toEqual([
    rowId(fix),
    rowId(failing),
    referenceId(rowId(failing)),
    statusId(rowId(failing)),
  ]);
});

test("selectable ids are unique", () => {
  return fc.assert(
    fc.property(displayTree(), (tree) => {
      const ids = selectableIds(tree, () => true);
      expect(new Set(ids).size).toBe(ids.length);
    }),
  );
});

test("counts only visible headings, rows, references, actor lines and status lines", () => {
  return fc.assert(
    fc.property(displayTree(), (tree) => {
      const ids = selectableIds(tree, () => true);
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

test("keeps section order and puts the reference, actor lines then status immediately after each row", () => {
  return fc.assert(
    fc.property(displayTree(), (tree) => {
      const ids = selectableIds(tree, () => true);
      const headings = sectionsWithIds(tree).map(({ id }) => id);
      expect(
        ids.filter((id) => id.startsWith("category:") || id.startsWith("repository:")),
      ).toEqual(headings);
      for (const row of rows(tree, true)) {
        const id = rowId(row);
        const index = ids.indexOf(id);
        expect(index).toBeGreaterThanOrEqual(0);
        const lines = row.summary
          ? [referenceId(id), ...row.actorLines.map((line) => actorId(id, line))]
          : [];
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
      expect(new Set(selectableIds(reversed, () => true))).toEqual(before);
    }),
  );
});

test("highlights the selected section, group, row, actor or status in the tree", () => {
  const { retry } = listFixtures();
  const tree = { ...retry.forYou, watching: [] };
  const ids = selectableIds(tree, () => true);
  const [section, group, row, reference, actor] = ids;
  const status = ids[ids.length - 1];
  const props = {
    tree,
    isOpen: () => true,
    onToggleDetails: vi.fn(),
    onSelect: vi.fn(),
    onToggle: vi.fn(),
    onOpen: vi.fn(),
    now,
  };
  const { rerender } = render(<SectionList {...props} selectedId={section} />);
  const button = (name: string | RegExp) => screen.getByRole("button", { name });
  expect(button("Review 2").hasAttribute("data-selected")).toBe(true);
  rerender(<SectionList {...props} selectedId={group} />);
  expect(button("0 of 3 reviewed PLA-482 2 PRs acme/platform").hasAttribute("data-selected")).toBe(
    true,
  );
  rerender(<SectionList {...props} selectedId={row} />);
  expect(
    button(/^3\/3 Wire retry into webhook sender Review requested sora 1h/).closest(
      "[data-selected]",
    ),
  ).not.toBeNull();
  rerender(<SectionList {...props} selectedId={reference} />);
  expect(button(referenceText(listFixtures().wire.reference)).hasAttribute("data-selected")).toBe(
    true,
  );
  rerender(<SectionList {...props} selectedId={actor} />);
  expect(
    button(/sora Review requested Wire retry into webhook sender 1h$/).hasAttribute(
      "data-selected",
    ),
  ).toBe(true);
  rerender(<SectionList {...props} selectedId={status} />);
  expect(button("Ready to merge").hasAttribute("data-selected")).toBe(true);
});

test("a Reply or fix row without actors selects and opens its failed check", () => {
  const { trees, failing } = listFixtures();
  const tree = trees.forYou;
  const ids = selectableIds(tree, () => true);
  const id = rowId(failing);
  expect(failing.actorLines).toEqual([]);
  expect(ids[ids.indexOf(id) + 1]).toBe(referenceId(id));
  expect(ids[ids.indexOf(id) + 2]).toBe(statusId(id));
  const onOpen = vi.fn();
  render(
    <SectionList
      tree={tree}
      isOpen={() => true}
      onToggleDetails={vi.fn()}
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

test("Right on an open row selects the reference and Down selects the first actor", () => {
  const { panel } = createFixtures(now);
  render(
    <IpcProvider client={new MockClient(now, panel)}>
      <PanelList state={panel} now={now} />
    </IpcProvider>,
  );
  fireEvent.keyDown(document.body, { key: "ArrowRight" });
  fireEvent.keyDown(document.body, { key: "ArrowRight" });
  const reference = screen.getByRole("button", { name: "acme/api #1412 yours" });
  expect(reference.hasAttribute("data-selected")).toBe(true);
  fireEvent.keyDown(document.body, { key: "ArrowDown" });
  const actor = screen.getByRole("button", { name: /^mika Changes requested/ });
  expect(actor.hasAttribute("data-selected")).toBe(true);
  expect(actor.parentElement?.previousElementSibling).toBe(reference.parentElement);
});
