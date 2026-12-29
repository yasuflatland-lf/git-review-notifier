import { LoaderCircle } from "lucide-react";

export function ProgressMark({ label }: { label: string }) {
  return (
    <LoaderCircle role="progressbar" aria-label={label} className="size-13 shrink-0 animate-spin" />
  );
}
