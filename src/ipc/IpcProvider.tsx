import { createContext, type ReactNode, useContext, useState } from "react";
import type { IpcClient } from "./client";
import { MockClient } from "./mockClient";
import { tauriClient } from "./tauriClient";

const IpcContext = createContext<IpcClient | null>(null);

export function IpcProvider({ children, client }: { children: ReactNode; client?: IpcClient }) {
  const [defaultClient] = useState(() =>
    import.meta.env.VITE_IPC === "mock" ? new MockClient() : tauriClient,
  );
  return <IpcContext.Provider value={client ?? defaultClient}>{children}</IpcContext.Provider>;
}

export function useIpc() {
  const client = useContext(IpcContext);
  if (!client) throw new Error("useIpc requires an IpcProvider");
  return client;
}
