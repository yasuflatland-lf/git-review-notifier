import * as fc from "fast-check";
import type { DisplayTreeDto } from "@/ipc/generated/DisplayTreeDto";
import type { EntryDto } from "@/ipc/generated/EntryDto";
import type { RowDto } from "@/ipc/generated/RowDto";
import type { SectionKeyDto } from "@/ipc/generated/SectionKeyDto";
import { listFixtures } from "./listFixtures";

const { fix, wire, rotate, blocked, ready } = listFixtures();
const lines = [...fix.actorLines, ...rotate.actorLines];
const actors = [...lines, ...blocked.actorLines].flatMap((line) => line.actors);
const actorLine = fc
  .tuple(fc.constantFrom(...lines), fc.constantFrom(...actors))
  .map(([line, actor]) => ({ ...line, actors: [actor] }));
const approval = fc
  .shuffledSubarray(actors, { minLength: 1 })
  .map((actors) => ({ ...blocked.actorLines[0], actors }));
const row = fc.record({
  actorLines: fc.uniqueArray(fc.oneof(actorLine, approval), {
    maxLength: 3,
    selector: (line) => (line.action === "approved" ? null : line.actors[0].login),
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

const categories = ["respond", "review", "approved", "teamRequest"] as const;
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
        sections: sections.map(({ collapsed, entries }, i) => {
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
