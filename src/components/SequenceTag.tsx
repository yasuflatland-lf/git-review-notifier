import type { SequenceDto } from "@/ipc/generated/SequenceDto";
import { Badge } from "./ui/badge";
export function SequenceTag({
  id,
  sequence: { position, length },
}: {
  id?: string;
  sequence: SequenceDto;
}) {
  return (
    <Badge id={id} className="h-21 shrink-0">
      {position}
      {length !== null && `/${length}`}
    </Badge>
  );
}
