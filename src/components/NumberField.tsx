import { useState } from "react";
import { Input } from "./ui/input";

type Props = {
  value: number;
  min: number;
  max: number;
  onCommit: (value: number) => void;
  disabled?: boolean;
  "aria-labelledby": string;
  "aria-describedby"?: string;
};

export function NumberField({ value, min, max, onCommit, disabled, ...aria }: Props) {
  const [draft, setDraft] = useState<string | null>(null);
  const [composition, setComposition] = useState<{ start: string; text: string } | null>(null);

  if (disabled && (draft !== null || composition !== null)) {
    setDraft(null);
    setComposition(null);
  }

  function edit(text: string) {
    const digits = text.replace(/[０-９]/g, (digit) => digit.normalize("NFKC"));
    if (/^\d*$/.test(digits) && digits.length <= String(max).length) setDraft(digits);
  }

  function commit() {
    if (draft === null) return;
    setDraft(null);
    const next = Number(draft);
    if (draft !== "" && next >= min && next <= max && next !== value) onCommit(next);
  }

  return (
    <Input
      {...aria}
      type="text"
      inputMode="numeric"
      disabled={disabled}
      className="h-21 w-55 shrink-0 rounded-5 py-1 text-right tabular-nums disabled:opacity-45"
      value={composition?.text ?? draft ?? String(value)}
      onCompositionStart={(event) => {
        const text = event.currentTarget.value;
        setComposition({ start: text, text });
      }}
      onCompositionEnd={(event) => {
        setComposition(null);
        const text = event.currentTarget.value;
        if (composition !== null && text !== composition.start) edit(text);
      }}
      onChange={(event) => {
        const text = event.currentTarget.value;
        if (composition !== null) setComposition({ ...composition, text });
        else edit(text);
      }}
      onKeyDown={(event) => {
        if (
          event.key !== "Enter" ||
          composition !== null ||
          event.nativeEvent.isComposing ||
          event.keyCode === 229
        )
          return;
        event.preventDefault();
        commit();
      }}
      onBlur={commit}
    />
  );
}
