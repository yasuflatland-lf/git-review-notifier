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
  change: (edit: (rows: readonly Pattern[]) => readonly Pattern[], save?: boolean) => void;
  newId: () => number;
  preview: (id: number, source: string) => Promise<PatternPreviewDto | undefined>;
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
