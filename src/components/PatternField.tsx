import { type ReactNode, type Ref, type SyntheticEvent, useId, useRef } from "react";
import { type MessageKey, useT } from "@/i18n";
import type { PatternSlotDto } from "@/ipc/generated/PatternSlotDto";
import type { Utf16RangeDto } from "@/ipc/generated/Utf16RangeDto";
import { Input } from "./ui/input";

type Props = {
  ref?: Ref<HTMLInputElement>;
  source: string;
  slots: PatternSlotDto[];
  errorKey: MessageKey | null;
  onChange: (source: string) => void;
};

export function tintRanges(
  text: string,
  ranges: Utf16RangeDto[],
  background: "bg-pattern-slot-bg" | "bg-search-highlight-bg",
) {
  const parts: ReactNode[] = [];
  let cursor = 0;
  for (const range of ranges) {
    const start = Math.max(cursor, range.start);
    const end = Math.min(text.length, range.end);
    if (end <= start) continue;
    parts.push(
      text.slice(cursor, start),
      <span key={start} className={`rounded-3 ${background}`}>
        {text.slice(start, end)}
      </span>,
    );
    cursor = end;
  }
  parts.push(text.slice(cursor));
  return parts;
}

export function PatternField({ ref, source, slots, errorKey, onChange }: Props) {
  const t = useT();
  const error = useId();
  const mirror = useRef<HTMLDivElement>(null);
  function alignMirror(event: SyntheticEvent<HTMLInputElement>) {
    if (mirror.current) mirror.current.scrollLeft = event.currentTarget.scrollLeft;
  }

  return (
    <div>
      <div className="relative rounded-8 bg-input-bg font-mono text-13">
        <div
          ref={mirror}
          aria-hidden
          className="pointer-events-none absolute inset-x-8 top-5 overflow-hidden whitespace-pre text-transparent"
        >
          {tintRanges(
            source,
            slots.map((slot) => slot.range),
            "bg-pattern-slot-bg",
          )}
          <span className="inline-block w-2" />
        </div>
        <Input
          ref={ref}
          spellCheck={false}
          autoComplete="off"
          aria-label={t("settings.grouping.selected")}
          aria-invalid={errorKey !== null}
          aria-describedby={errorKey ? error : undefined}
          className="relative bg-transparent font-mono"
          value={source}
          onChange={(event) => onChange(event.currentTarget.value)}
          onScroll={alignMirror}
          onSelect={alignMirror}
        />
      </div>
      {errorKey && (
        <div id={error} className="mt-2 text-11 whitespace-nowrap text-alert-failure-text">
          {t(errorKey)}
        </div>
      )}
    </div>
  );
}
