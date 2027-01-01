import * as fc from "fast-check";
import type { ActorLineDto } from "@/ipc/generated/ActorLineDto";
import type { DisplayTreeDto } from "@/ipc/generated/DisplayTreeDto";
import type { EntryDto } from "@/ipc/generated/EntryDto";
import type { RowDto } from "@/ipc/generated/RowDto";
import type { SectionKeyDto } from "@/ipc/generated/SectionKeyDto";
import { listFixtures } from "./listFixtures";

const { fix, wire, rotate, blocked, ready } = listFixtures();
const reply = fix.actorLines[1].activity;
if (reply.kind !== "replied") throw new Error("Expected a reply in the fix fixture");
const actors = [...fix.actorLines, ...rotate.actorLines, ...blocked.actorLines].flatMap(
  ({ activity }) => activity.by,
);
const actor = fc.constantFrom(...actors);
const actorLine = fc.oneof(
  actor.map<ActorLineDto>((by) => ({
    ...fix.actorLines[0],
    activity: { kind: "changesRequested", by },
  })),
  actor.map<ActorLineDto>((by) => ({
    ...fix.actorLines[1],
    activity: { ...reply, by },
  })),
  actor.map<ActorLineDto>((by) => ({
    ...rotate.actorLines[0],
    activity: { kind: "reviewRequested", by, from: "me" },
  })),
  fc.shuffledSubarray(actors, { minLength: 1 }).map<ActorLineDto>((by) => ({
    ...blocked.actorLines[0],
    activity: { kind: "approved", by },
  })),
);
const row = fc.record({
  newActivity: fc.boolean(),
  showReference: fc.boolean(),
  actorLines: fc.uniqueArray(actorLine, {
    maxLength: 3,
    selector: ({ activity }) => (activity.kind === "approved" ? null : activity.by.login),
  }),
  statusLine: fc.constantFrom(null, ready.statusLine, blocked.statusLine, wire.statusLine),
});
const categories = ["respond", "review", "approved", "reviewFollowUp", "teamRequest"] as const;
const categoryKeys = categories.map<SectionKeyDto>((category) => ({ kind: "category", category }));
const repositoryKeys = ["platform", "api", "web", "legacy-billing"].map<SectionKeyDto>((name) => ({
  kind: "repository",
  repository: { owner: "acme", name },
}));

export function displayTree(): fc.Arbitrary<DisplayTreeDto> {
  return fc
    .record({
      keys: fc.constantFrom(categoryKeys, repositoryKeys),
      filtered: fc.boolean(),
    })
    .chain(({ keys, filtered }) => {
      const group = fc.record({
        collapsed: fc.boolean(),
        rows: fc.array(row, { minLength: filtered ? 1 : 2, maxLength: 3 }),
      });
      const section = fc.record({
        key: fc.constantFrom(...keys),
        collapsed: fc.boolean(),
        muted: fc.boolean(),
        entries: fc.array(fc.oneof(row, group), { minLength: 1, maxLength: 4 }),
      });
      const tab = fc.uniqueArray(section, { selector: ({ key }) => key, maxLength: keys.length });

      return fc.tuple(tab, tab).map(([toDo, watching]) => {
        let number = 0;
        let watchingHasNewActivity = false;
        const collapseState = new Map<string, boolean>();
        function collapsed(id: string, value: boolean) {
          if (filtered) return false;
          const saved = collapseState.get(id) ?? value;
          collapseState.set(id, saved);
          return saved;
        }

        function sections(items: typeof toDo, isWatching: boolean) {
          return items.map(({ key, collapsed: sectionCollapsed, muted, entries }) => {
            const repository =
              key.kind === "repository" ? key.repository : wire.pullRequest.repository;
            const id =
              key.kind === "category" ? key.category : `${repository.owner}/${repository.name}`;
            const start = number;
            function makeRow(
              fields: Pick<RowDto, "actorLines" | "statusLine" | "newActivity" | "showReference">,
            ) {
              number += 1;
              if (isWatching && fields.newActivity) watchingHasNewActivity = true;
              return {
                ...wire,
                ...fields,
                summary: fields.actorLines.length || fields.statusLine ? wire.summary : null,
                detailsMatched: false,
                pullRequest: { ...wire.pullRequest, repository, number },
              };
            }
            const children = entries.map<EntryDto>((entry, index) => {
              if (!("rows" in entry)) return { kind: "row", row: makeRow(entry) };
              const groupKey = `PLA-${index + 1}`;
              const rows = entry.rows.map(makeRow);
              return {
                kind: "group",
                group: {
                  key: groupKey,
                  label: groupKey,
                  repository: key.kind === "category" ? repository : null,
                  count: rows.length,
                  progress: null,
                  collapsed: collapsed(`${id}:${groupKey}`, entry.collapsed),
                  rows,
                },
              };
            });
            return {
              key,
              collapsed: collapsed(id, sectionCollapsed),
              entries: children,
              count: number - start,
              muted: isWatching && key.kind === "repository" && muted,
            };
          });
        }
        const toDoSections = sections(toDo, false);
        const watchingSections = sections(watching, true);
        return {
          toDo: toDoSections,
          watching: watchingSections,
          watchingHasNewActivity,
          matchCount: filtered ? number : null,
        };
      });
    });
}
