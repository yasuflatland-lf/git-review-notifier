import {
  createContext,
  type ReactNode,
  useCallback,
  useContext,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import { hasKind, useCommandFailure } from "@/ipc/commandFailure";
import type { PatternErrorDto } from "@/ipc/generated/PatternErrorDto";
import type { PatternPreviewDto } from "@/ipc/generated/PatternPreviewDto";
import type { PatternRuleDto } from "@/ipc/generated/PatternRuleDto";
import { useIpc } from "@/ipc/IpcProvider";
import { send } from "@/ipc/send";
import { accept, fromRules, type Pattern, toRules } from "./patternRows";

export type PatternStore = {
  rows: readonly Pattern[];
  saveFailure: PatternErrorDto | undefined;
  /** Applies `edit` to the latest rows. Does nothing when `edit` returns its argument.
   *  Saves `toRules` of the result unless `save` is false. */
  change: (edit: (rows: readonly Pattern[]) => readonly Pattern[], save?: boolean) => void;
  /** An id no row has had. */
  newId: () => number;
  /** Asks Rust for a preview of `source` for the row. Resolves to `undefined` when a later request
   *  for the same row was made, the row was forgotten, or the command failed. When the preview is
   *  not rejected, the store accepts `source` for the row and saves, even after the page has closed. */
  preview: (id: number, source: string) => Promise<PatternPreviewDto | undefined>;
  /** Drops the pending preview of a removed row. */
  forget: (id: number) => void;
};

function usePatternRows(initial: PatternRuleDto[]): PatternStore {
  const client = useIpc();
  const { failure: saveFailure, run } = useCommandFailure((reason) =>
    hasKind<PatternErrorDto>(reason, "rejected") ? reason : undefined,
  );
  const [rows, setRows] = useState<readonly Pattern[]>(() => fromRules(initial));
  const nextId = useRef(rows.length);
  // Pending previews need the latest order and switches even after the page closes.
  const latest = useRef(rows);
  const requests = useRef(new Map<number, symbol>());

  const change = useCallback<PatternStore["change"]>(
    (edit, save = true) => {
      const next = edit(latest.current);
      if (next === latest.current) return;
      latest.current = next;
      setRows(next);
      if (save) run(client.savePatterns(toRules(next)));
    },
    [client, run],
  );

  const preview = useCallback(
    (id: number, source: string) => {
      const request = Symbol();
      requests.current.set(id, request);
      const command = client.previewPattern(source).then((value) => {
        if (requests.current.get(id) !== request) return;
        if (value.outcome.kind !== "rejected") change((rows) => accept(rows, id, source));
        return value;
      });
      send(command);
      return command.catch(() => undefined);
    },
    [client, change],
  );

  useLayoutEffect(() => {
    const pending = requests.current;
    return () => pending.clear();
  }, []);

  return {
    rows,
    saveFailure,
    change,
    newId: () => nextId.current++,
    preview,
    forget: (id) => {
      requests.current.delete(id);
    },
  };
}

const PatternsContext = createContext<PatternStore | null>(null);

export function PatternsProvider({
  initial,
  children,
}: {
  initial: PatternRuleDto[];
  children: ReactNode;
}) {
  const patterns = usePatternRows(initial);
  return <PatternsContext value={patterns}>{children}</PatternsContext>;
}

export function usePatternList(): PatternStore {
  const patterns = useContext(PatternsContext);
  if (!patterns) throw new Error("usePatternList requires a PatternsProvider");
  return patterns;
}
