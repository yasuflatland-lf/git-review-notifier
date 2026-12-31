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
import type { PatternRuleDto } from "@/ipc/generated/PatternRuleDto";
import { useIpc } from "@/ipc/IpcProvider";

export type Pattern = PatternRuleDto & { id: number; accepted: string | null };

function usePatternRows(initial: PatternRuleDto[]) {
  const client = useIpc();
  const { failure: saveFailure, run } = useCommandFailure((reason) =>
    hasKind<PatternErrorDto>(reason, "rejected") ? reason : undefined,
  );
  const [rows, setRows] = useState<Pattern[]>(() =>
    initial.map((rule, id) => ({ ...rule, id, accepted: rule.source })),
  );
  const nextId = useRef(rows.length);
  // Pending previews need the latest order and switches even after the page closes.
  const latest = useRef(rows);
  const requests = useRef(new Map<number, symbol>());

  const update = useCallback(
    (next: Pattern[], save = true) => {
      latest.current = next;
      setRows(next);
      if (save) {
        const patterns = next.flatMap(({ kind, accepted, enabled }) =>
          accepted === null ? [] : [{ kind, source: accepted, enabled }],
        );
        run(client.savePatterns(patterns));
      }
    },
    [client, run],
  );

  useLayoutEffect(() => {
    const pending = requests.current;
    return () => pending.clear();
  }, []);

  return { rows, latest, requests, nextId, update, saveFailure };
}

const PatternsContext = createContext<ReturnType<typeof usePatternRows> | null>(null);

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

export function usePatternList() {
  const patterns = useContext(PatternsContext);
  if (!patterns) throw new Error("usePatternList requires a PatternsProvider");
  return patterns;
}
