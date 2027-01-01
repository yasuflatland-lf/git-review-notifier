import type { SequenceDto } from "@/ipc/generated/SequenceDto";
import { Badge } from "./ui/badge";
export function SequenceTag({ sequence: { position, length } }: { sequence: SequenceDto }) {
  return (
    <Badge className="shrink-0">
      {position}
      {length !== null && `/${length}`}
    </Badge>
  );
}
