import { type Ref, type SyntheticEvent, useId, useRef } from "react";
import { type MessageKey, useT } from "@/i18n";
import type { Utf16RangeDto } from "@/ipc/generated/Utf16RangeDto";
import { splitByRanges } from "@/lib/split-by-ranges";
import { FailureText } from "./FailureText";
import { Input } from "./ui/input";

type Props = {
  ref?: Ref<HTMLInputElement>;
  label: string;
  source: string;
  slots: Utf16RangeDto[];
  errorKey: MessageKey | null;
  onChange: (source: string) => void;
  onConfirm?: () => void;
};

export function PatternField({ ref, label, source, slots, errorKey, onChange, onConfirm }: Props) {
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
          {splitByRanges(source, slots).map((part) =>
            part.marked ? (
              <span key={part.start} className="rounded-3 bg-pattern-field-slot-bg">
                {part.text}
              </span>
            ) : (
              part.text
            ),
          )}
          <span className="inline-block w-2" />
        </div>
        <Input
          ref={ref}
          spellCheck={false}
          autoComplete="off"
          aria-label={label}
          aria-invalid={errorKey !== null}
          aria-describedby={errorKey ? error : undefined}
          className="relative bg-transparent font-mono"
          value={source}
          onChange={(event) => onChange(event.currentTarget.value)}
          onKeyDown={(event) => {
            if (event.key !== "Enter" || event.nativeEvent.isComposing || event.keyCode === 229)
              return;
            onConfirm?.();
          }}
          onScroll={alignMirror}
          onSelect={alignMirror}
        />
      </div>
      {errorKey && (
        <div className="mt-2 whitespace-nowrap">
          <FailureText id={error} announce={false}>
            {t(errorKey)}
          </FailureText>
        </div>
      )}
    </div>
  );
}
