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

export function Login({ state, account }: { state: LoginStateDto; account: AccountDto | null }) {
  const t = useT();
  const ipc = useIpc();
  const [pending, setPending] = useState(false);
  const [scope, setScope] = useState<AccessScopeDto>("privateIncluded");
  const [tokenError, setTokenError] = useState<LoginFailureDto | null>(null);

  function startLogin() {
    setTokenError(null);
    setPending(true);
    send(ipc.startLogin(scope).finally(() => setPending(false)));
  }

  return (
    <div className="flex flex-col gap-21 overflow-y-auto p-13">
      {state.kind === "showingCode" && (
        <ShowCode key={`${state.userCode}:${state.expiresAt}`} state={state} />
      )}
      {state.kind === "done" && <Done account={account} />}
      {(state.kind === "idle" || state.kind === "failed") && (
        <>
          {state.kind === "failed" && !tokenError && (
            <Banner kind="failure" text={failureMessage(state.failure, t)} />
          )}
          <ChoosePermission
            scope={scope}
            onChange={setScope}
            pending={pending}
            onStart={startLogin}
          />
          <TokenLogin
            scope={scope}
            error={tokenError}
            onError={setTokenError}
            pending={pending}
            onPendingChange={setPending}
          />
        </>
      )}
    </div>
  );
}
