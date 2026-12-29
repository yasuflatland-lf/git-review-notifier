import { Fragment } from "react";
import type { MarkedTextDto } from "@/ipc/generated/MarkedTextDto";

export function MarkedText({ text: { text, ranges } }: { text: MarkedTextDto }) {
  let offset = 0;
  const parts = ranges.map(({ start, end }) => {
    const before = text.slice(offset, start);
    offset = end;
    return (
      <Fragment key={start}>
        {before}
        <mark className="rounded-3 bg-search-highlight-bg text-inherit in-data-selected:bg-search-selected-highlight-bg">
          {text.slice(start, end)}
        </mark>
      </Fragment>
    );
  });
  return (
    <>
      {parts}
      {text.slice(offset)}
    </>
  );
}
