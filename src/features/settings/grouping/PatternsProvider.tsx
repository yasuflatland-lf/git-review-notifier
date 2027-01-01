import { createContext, type ReactNode, useContext, useEffect, useRef, useState } from "react";
import { hasKind, useCommandFailure } from "@/ipc/commandFailure";
import type { PatternErrorDto } from "@/ipc/generated/PatternErrorDto";
import type { PatternRuleDto } from "@/ipc/generated/PatternRuleDto";
import { useIpc } from "@/ipc/IpcProvider";
import { fromRules, type Pattern, toRules } from "./patternRows";

type Edit = (rows: readonly Pattern[]) => readonly Pattern[];

export type PatternStore = {
  rows: readonly Pattern[];
  saveFailure: boolean;
  /** Applies `edit` to the latest rows at once and saves them. Does nothing when `edit` returns its
   *  argument. */
  change: (edit: Edit) => void;
  /** Saves `edit` of the rows and applies it once saved. Resolves to whether it was saved. `edit`
   *  can run more than once. */
  confirm: (edit: Edit) => Promise<boolean>;
  /** An id no row has had. */
  newId: () => number;
};

const isSaveFailure = (reason: unknown) => hasKind<PatternErrorDto>(reason, "rejected", "notSaved");

function usePatternRows(initial: PatternRuleDto[]): PatternStore {
  const client = useIpc();
  const { failure, clear, run } = useCommandFailure((reason) =>
    isSaveFailure(reason) ? reason : undefined,
  );
  const [confirmFailed, setConfirmFailed] = useState(false);
  const [rows, setRows] = useState<readonly Pattern[]>(() => fromRules(initial));
  const nextId = useRef(rows.length);
  // A confirmation in progress needs the changes made since it started.
  const latest = useRef(rows);
  // Leaving the account unmounts the provider. A repeated save would then reach the next account.
  const active = useRef(true);
  useEffect(() => {
    active.current = true;
    return () => {
      active.current = false;
    };
  }, []);

  function apply(next: readonly Pattern[]) {
    latest.current = next;
    setRows(next);
  }

  function change(edit: Edit) {
    const next = edit(latest.current);
    if (next === latest.current) return;
    apply(next);
    setConfirmFailed(false);
    run(client.savePatterns(toRules(next)));
  }

  async function confirm(edit: Edit) {
    clear();
    setConfirmFailed(false);
    let base: readonly Pattern[];
    try {
      do {
        base = latest.current;
        await client.savePatterns(toRules(edit(base)));
        // A change made during the save wrote the file without this edit, so save both.
      } while (base !== latest.current && active.current);
    } catch (error) {
      if (!isSaveFailure(error)) console.error(error);
      setConfirmFailed(true);
      return false;
    }
    apply(edit(base));
    return true;
  }

  return {
    rows,
    saveFailure: failure !== undefined || confirmFailed,
    change,
    confirm,
    newId: () => nextId.current++,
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
