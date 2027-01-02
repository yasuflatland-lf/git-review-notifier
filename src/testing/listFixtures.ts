import { createFixtures } from "@/ipc/fixtures";
import type { ReferenceTextDto } from "@/ipc/generated/ReferenceTextDto";

export function referenceText(reference: ReferenceTextDto): string {
  const { repository, number } = reference;
  return repository
    ? `${repository.owner.text}${repository.name.text} ${number.text}`
    : number.text;
}

export const now = 1_700_000_000_000;
export function listFixtures() {
  const { trees, retry } = createFixtures(now);
  const rows = [...trees.forYou.toDo, ...trees.forYou.watching].flatMap((section) =>
    section.entries.flatMap((entry) => (entry.kind === "row" ? [entry.row] : entry.group.rows)),
  );
  const [fix, failing, wire, , , blocked, ready, rotate, , waiting, followUp, team] = rows;
  return { trees, retry, fix, failing, wire, rotate, waiting, blocked, ready, followUp, team };
}
