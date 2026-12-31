import { useRef } from "react";
import { send } from "@/ipc/send";

// Only the latest command for each key can hand control back to received state.
export function usePending<T>() {
  const requests = useRef(new Map<string, { value: T }>());
  function request(key: string, value: T, command: Promise<void>) {
    const current = { value };
    requests.current.set(key, current);
    send(
      command.finally(() => {
        if (requests.current.get(key) === current) requests.current.delete(key);
      }),
    );
  }
  return {
    value: (key: string) => requests.current.get(key)?.value,
    request,
  };
}
