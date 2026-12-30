import type { MarkedTextDto } from "@/ipc/generated/MarkedTextDto";
import { splitByRanges } from "@/lib/split-by-ranges";

export function MarkedText({ text: { text, ranges } }: { text: MarkedTextDto }) {
  return splitByRanges(text, ranges).map((part) =>
    part.marked ? (
      <mark
        key={part.start}
        className="rounded-3 bg-search-highlight-bg text-inherit in-data-selected:bg-search-selected-highlight-bg"
      >
        {part.text}
      </mark>
    ) : (
      part.text
    ),
  );
}
