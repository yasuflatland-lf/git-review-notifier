import type { SequenceDto } from "@/ipc/generated/SequenceDto";
import { Badge } from "./ui/badge";
export function SequenceTag({ sequence: { position, length } }: { sequence: SequenceDto }) {
  return (
    <Badge className="shrink-0 in-data-selected:bg-action-badge-selected-bg in-data-selected:text-action-badge-selected-text in-data-selected:inset-ring-1 in-data-selected:inset-ring-action-badge-selected-ring">
      {position}
      {length !== null && `/${length}`}
    </Badge>
  );
}
