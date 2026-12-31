import { useCallback, useEffect, useState } from "react";
import type { RepositoryListDto } from "@/ipc/generated/RepositoryListDto";
import type { RepositoryNameDto } from "@/ipc/generated/RepositoryNameDto";
import { useIpc } from "@/ipc/IpcProvider";
import { send } from "@/ipc/send";

export function useRepositories() {
  const client = useIpc();
  const [result, setResult] = useState<RepositoryListDto & { query: string }>();
  const [request, setRequest] = useState({ query: "" });
  const setQuery = useCallback((query: string) => {
    setRequest((previous) => (previous.query === query ? previous : { query }));
  }, []);

  useEffect(() => {
    const { query } = request;
    let current = true;
    send(
      client.repositories(query).then(({ entries }) => {
        if (current) setResult({ query, entries });
      }),
    );
    return () => {
      current = false;
    };
  }, [client, request]);

  function setMuted(repository: RepositoryNameDto, muted: boolean) {
    send(
      client.setRepositoryMuted(repository, muted).then(() => {
        setRequest(({ query }) => ({ query }));
      }),
    );
  }

  return { query: request.query, setQuery, result, setMuted };
}
