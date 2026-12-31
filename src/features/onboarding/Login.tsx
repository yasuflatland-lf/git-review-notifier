import { useState } from "react";
import { Banner } from "@/components/Banner";
import { useT } from "@/i18n";
import type { AccessScopeDto } from "@/ipc/generated/AccessScopeDto";
import type { AccountDto } from "@/ipc/generated/AccountDto";
import type { LoginFailureDto } from "@/ipc/generated/LoginFailureDto";
import type { LoginStateDto } from "@/ipc/generated/LoginStateDto";
import { useIpc } from "@/ipc/IpcProvider";
import { send } from "@/ipc/send";
import { ChoosePermission } from "./ChoosePermission";
import { Done } from "./Done";
import { failureMessage } from "./failureMessage";
import { ShowCode } from "./ShowCode";
import { TokenLogin } from "./TokenLogin";
import { usePermissionChoices } from "./usePermissionChoices";

export function Login({ state, account }: { state: LoginStateDto; account: AccountDto | null }) {
  const t = useT();
  const ipc = useIpc();
  const [pending, setPending] = useState(false);
  const choices = usePermissionChoices();
  const [scope, setScope] = useState<AccessScopeDto>();
  const choice = choices?.find((item) => item.scope === scope) ?? choices?.[0];
  const [tokenError, setTokenError] = useState<LoginFailureDto | null>(null);

  const choosing = state.kind === "idle" || state.kind === "failed";
  if (choosing && !choice) return null;

  function startLogin(scope: AccessScopeDto) {
    setTokenError(null);
    setPending(true);
    send(ipc.startLogin(scope).finally(() => setPending(false)));
  }

  return (
    <div className="flex flex-col gap-34 overflow-y-auto p-21">
      {state.kind === "showingCode" && (
        <ShowCode key={`${state.userCode}:${state.expiresAt}`} state={state} />
      )}
      {state.kind === "done" && <Done account={account} />}
      {choosing && choices && choice && (
        <>
          {state.kind === "failed" && !tokenError && (
            <Banner kind="failure" text={failureMessage(state.failure, choices, t)} />
          )}
          <ChoosePermission
            choices={choices}
            scope={choice.scope}
            onChange={setScope}
            pending={pending}
            onStart={() => startLogin(choice.scope)}
          />
          <TokenLogin
            choice={choice}
            error={tokenError && failureMessage(tokenError, choices, t)}
            onError={setTokenError}
            pending={pending}
            onPendingChange={setPending}
          />
        </>
      )}
    </div>
  );
}
