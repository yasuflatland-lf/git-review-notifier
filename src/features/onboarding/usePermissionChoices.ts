import { useEffect, useState } from "react";
import type { IpcClient } from "@/ipc/client";
import type { PermissionChoiceDto } from "@/ipc/generated/PermissionChoiceDto";
import { useIpc } from "@/ipc/IpcProvider";

const requests = new WeakMap<IpcClient, Promise<PermissionChoiceDto[] | undefined>>();

export function usePermissionChoices(): PermissionChoiceDto[] | undefined {
  const client = useIpc();
  const [result, setResult] = useState<{ client: IpcClient; choices: PermissionChoiceDto[] }>();

  useEffect(() => {
    let request = requests.get(client);
    if (!request) {
      request = client.permissionChoices().catch((error) => {
        requests.delete(client);
        console.error(error);
        return undefined;
      });
      requests.set(client, request);
    }
    let active = true;
    void request.then((choices) => {
      if (active && choices) setResult({ client, choices });
    });
    return () => {
      active = false;
    };
  }, [client]);

  return result?.client === client ? result.choices : undefined;
}
