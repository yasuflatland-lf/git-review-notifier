import { useEffectEvent, useLayoutEffect, useState } from "react";

/** Shows the viewer's latest edit until the saved value matches it or its command fails. */
export function usePendingEdit<T>(
  saved: T,
  equal: (a: T, b: T) => boolean,
  save: (next: T) => Promise<unknown>,
): { shown: T; commit: (next: T) => void } {
  const [pending, setPending] = useState<{ value: T }>();

  // Only a push can confirm an edit, even when it returns to the starting value.
  const confirm = useEffectEvent((value: T) => {
    setPending((current) => (current && equal(current.value, value) ? undefined : current));
  });
  useLayoutEffect(() => {
    confirm(saved);
  }, [saved]);

  function commit(next: T) {
    // Two commands can save the same value.
    const edit = { value: next };
    setPending(edit);
    void save(next).catch((error) => {
      setPending((current) => (current === edit ? undefined : current));
      console.error(error);
    });
  }

  return { shown: pending ? pending.value : saved, commit };
}
