import { createFixtures } from "@/ipc/fixtures";

export const now = 1_700_000_000_000;
export function listFixtures() {
  const { trees, retry } = createFixtures(now);
  const rows = [...trees.forYou.toDo, ...trees.forYou.watching].flatMap((section) =>
    section.entries.flatMap((entry) => (entry.kind === "row" ? [entry.row] : entry.group.rows)),
  );
  const [fix, wire, , , blocked, ready, rotate, , waiting, team] = rows;
  return { trees, retry, fix, wire, rotate, waiting, blocked, ready, team };
}
