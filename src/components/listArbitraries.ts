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
  actorLines: fc.uniqueArray(actorLine, {
    maxLength: 3,
    selector: ({ activity }) => (activity.kind === "approved" ? null : activity.by.login),
  }),
  statusLine: fc.constantFrom(null, ready.statusLine),
});
const group = fc.record({
  collapsed: fc.boolean(),
  rows: fc.array(row, { minLength: 1, maxLength: 3 }),
});
const section = fc.record({
  collapsed: fc.boolean(),
  entries: fc.array(fc.oneof(row, group), { maxLength: 4 }),
});

const categories = ["respond", "review", "approved", "reviewFollowUp", "teamRequest"] as const;
const keys = fc.oneof(
  fc
    .shuffledSubarray(categories)
    .map((values) => values.map<SectionKeyDto>((category) => ({ kind: "category", category }))),
  fc.shuffledSubarray(["platform", "api", "web", "legacy-billing"]).map((names) =>
    names.map<SectionKeyDto>((name) => ({
      kind: "repository",
      repository: { owner: "acme", name },
    })),
  ),
);

export function displayTree(): fc.Arbitrary<DisplayTreeDto> {
  return keys.chain((keys) =>
    fc.array(section, { minLength: keys.length, maxLength: keys.length }).map((sections) => {
      let number = 0;
      return {
        matchCount: null,
        watching: [],
        watchingHasNewActivity: false,
        toDo: sections.map(({ collapsed, entries }, i) => {
          const key = keys[i];
          const repository =
            key.kind === "repository" ? key.repository : wire.pullRequest.repository;
          const start = number;
          function makeRow(fields: Pick<RowDto, "actorLines" | "statusLine">) {
            number += 1;
            return { ...wire, ...fields, pullRequest: { ...wire.pullRequest, repository, number } };
          }
          const items = entries.map<EntryDto>((entry, index) => {
            if (!("rows" in entry)) return { kind: "row", row: makeRow(entry) };
            const key = `PLA-${index + 1}`;
            const rows = entry.rows.map(makeRow);
            return {
              kind: "group",
              group: {
                key,
                label: key,
                repository,
                count: rows.length,
                collapsed: entry.collapsed,
                rows,
              },
            };
          });
          return { key, collapsed, entries: items, count: number - start, muted: false };
        }),
      };
    }),
  );
}
