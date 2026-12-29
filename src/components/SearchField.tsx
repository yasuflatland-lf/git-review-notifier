import { Search, X } from "lucide-react";
import {
  type KeyboardEvent,
  type Ref,
  useImperativeHandle,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import { useT } from "@/i18n";
import { Button } from "./Button";
import { Input } from "./ui/input";

export type SearchFieldHandle = { openWith: (text: string) => void };
type Props = {
  open: boolean;
  query: string;
  matchCount: number | null;
  onOpenChange: (open: boolean) => void;
  onQueryChange: (text: string) => void;
  placeholderKey: "panel.search.placeholder" | "settings.muted.search.placeholder";
  ref?: Ref<SearchFieldHandle>;
};

function focusEnd(input: HTMLInputElement) {
  input.focus();
  input.setSelectionRange(input.value.length, input.value.length);
}

export function SearchField({
  open,
  query,
  matchCount,
  onOpenChange,
  onQueryChange,
  placeholderKey,
  ref,
}: Props) {
  const t = useT();
  const prefix =
    placeholderKey === "panel.search.placeholder" ? "panel.search" : "settings.muted.search";
  const button = useRef<HTMLButtonElement>(null);
  const input = useRef<HTMLInputElement>(null);
  const restore = useRef(false);
  const pending = useRef<string | null>(null);
  const [draft, setDraft] = useState<string | null>(null);

  useImperativeHandle(ref, () => ({
    openWith(text) {
      if (input.current && text === query) focusEnd(input.current);
      else pending.current = text;
      onQueryChange(text);
      onOpenChange(true);
    },
  }));

  useLayoutEffect(() => {
    if (open && input.current) focusEnd(input.current);
    if (!open) {
      setDraft(null);
      pending.current = null;
      if (restore.current) button.current?.focus();
      restore.current = false;
    }
  }, [open]);

  useLayoutEffect(() => {
    if (open && input.current && pending.current === query) {
      focusEnd(input.current);
      pending.current = null;
    }
  }, [query, open]);

  function close() {
    restore.current = true;
    onQueryChange("");
    onOpenChange(false);
  }

  function handleKey(event: KeyboardEvent) {
    if (event.key !== "Escape" && event.key !== "Enter") return;
    if (draft !== null || event.nativeEvent.isComposing || event.keyCode === 229) {
      event.stopPropagation();
      return;
    }
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      close();
    }
  }

  if (!open)
    return (
      <Button
        ref={button}
        variant="ghost"
        size="icon-lg"
        aria-label={t(`${prefix}.button`)}
        onClick={() => onOpenChange(true)}
      >
        <Search aria-hidden strokeWidth={1.25} />
      </Button>
    );

  return (
    <div className="flex h-34 w-full min-w-1 flex-1 animate-search items-center gap-5 rounded-8 bg-input-bg p-5 text-row-faint-text inset-ring-1 inset-ring-input-border focus-within:inset-ring-2 focus-within:inset-ring-control-focus">
      <Search aria-hidden className="mx-3 size-13 shrink-0" />
      <Input
        ref={input}
        spellCheck={false}
        autoComplete="off"
        onKeyDown={handleKey}
        aria-label={t(placeholderKey)}
        placeholder={t(placeholderKey)}
        className="min-w-1 flex-1 bg-transparent p-1 inset-ring-0 outline-none"
        value={draft ?? query}
        onCompositionStart={(event) => setDraft(event.currentTarget.value)}
        onCompositionEnd={(event) => {
          setDraft(null);
          onQueryChange(event.currentTarget.value);
        }}
        onChange={(event) => {
          const text = event.currentTarget.value;
          if (
            draft !== null ||
            (event.nativeEvent instanceof InputEvent && event.nativeEvent.isComposing)
          )
            setDraft(text);
          else if (text !== query) onQueryChange(text);
        }}
      />
      {matchCount !== null && query.trim() !== "" && (
        <span aria-live="polite" className="text-11 whitespace-nowrap tabular-nums">
          {t(`${prefix}.matches`, { count: matchCount })}
        </span>
      )}
      <Button
        variant="ghost"
        size="icon"
        aria-label={t(`${prefix}.close`)}
        onClick={close}
        onKeyDown={handleKey}
      >
        <X aria-hidden />
      </Button>
    </div>
  );
}
