import type { SequenceDto } from "@/ipc/generated/SequenceDto";
import { Badge } from "./ui/badge";
export function SequenceTag({ sequence: { position, length } }: { sequence: SequenceDto }) {
  return (
    <Badge className="shrink-0 in-data-selected:bg-sequence-tag-selected-bg in-data-selected:text-sequence-tag-selected-text in-data-selected:inset-ring-1 in-data-selected:inset-ring-sequence-tag-selected-ring">
      {position}
      {length !== null && `/${length}`}
    </Badge>
  );
}
