import { useCallback, useLayoutEffect, useRef, useState } from "react";

/** True when `reason` is an object whose `kind` is one of `kinds`. */
export function hasKind<Dto extends { kind: string }>(
  reason: unknown,
  ...kinds: Dto["kind"][]
): reason is Dto {
  return (
    typeof reason === "object" &&
    reason !== null &&
    "kind" in reason &&
    kinds.some((kind) => kind === reason.kind)
  );
}

export type CommandFailure<Failure> = {
  /** The accepted failure of the latest `run`, until the next `run` or `clear`. */
  failure: Failure | undefined;
  clear: () => void;
  run: (command: Promise<unknown>) => void;
};

export function useCommandFailure<Failure>(
  accept: (reason: unknown) => Failure | undefined,
): CommandFailure<Failure> {
  const [failure, setFailure] = useState<Failure>();
  const latestAccept = useRef(accept);
  useLayoutEffect(() => {
    latestAccept.current = accept;
  }, [accept]);

  const attempt = useRef(0);
  const clear = useCallback(() => {
    attempt.current++;
    setFailure(undefined);
  }, []);
  const run = useCallback(
    (command: Promise<unknown>) => {
      clear();
      const current = attempt.current;
      void command.catch((reason) => {
        const accepted = latestAccept.current(reason);
        if (accepted === undefined) console.error(reason);
        else if (current === attempt.current) setFailure(() => accepted);
      });
    },
    [clear],
  );

  return { failure, clear, run };
}
