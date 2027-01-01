import type { SequenceDto } from "@/ipc/generated/SequenceDto";
import { Badge } from "./ui/badge";
export function SequenceTag({ sequence: { position, length } }: { sequence: SequenceDto }) {
  return (
    <Badge className="shrink-0 on-accent:bg-sequence-tag-selected-bg on-accent:text-sequence-tag-selected-text on-accent:inset-ring-1 on-accent:inset-ring-sequence-tag-selected-ring">
      {position}
      {length !== null && `/${length}`}
    </Badge>
  );
}
