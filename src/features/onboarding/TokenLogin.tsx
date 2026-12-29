import { type FormEvent, useEffect, useRef, useState } from "react";
import { Button } from "@/components/Button";
import { PasswordField } from "@/components/PasswordField";
import { useT } from "@/i18n";
import type { AccessScopeDto } from "@/ipc/generated/AccessScopeDto";
import type { LoginErrorDto } from "@/ipc/generated/LoginErrorDto";
import type { LoginFailureDto } from "@/ipc/generated/LoginFailureDto";
import { useIpc } from "@/ipc/IpcProvider";
import { failureMessage } from "./failureMessage";

type Props = {
  scope: AccessScopeDto;
  pending: boolean;
  onPendingChange: (pending: boolean) => void;
  error: LoginFailureDto | null;
  onError: (failure: LoginFailureDto | null) => void;
};

export function TokenLogin({ scope, error, onError, pending, onPendingChange }: Props) {
  const t = useT();
  const ipc = useIpc();
  const [open, setOpen] = useState(false);
  const [token, setToken] = useState("");
  const input = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (open) input.current?.focus();
  }, [open]);

  if (!open)
    return (
      <Button variant="ghost" onClick={() => setOpen(true)}>
        {t("login.token.entry")}
      </Button>
    );

  const url = `https://github.com/settings/tokens/new?scopes=${scope === "privateIncluded" ? "repo" : "public_repo"}`;
  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!token || pending) return;
    onPendingChange(true);
    try {
      await ipc.loginWithToken(token);
      onError(null);
    } catch (reason) {
      const rejection = reason as LoginErrorDto;
      onError(rejection?.kind === "failed" ? rejection.failure : { kind: "unavailable" });
    } finally {
      setToken("");
      onPendingChange(false);
    }
  }

  return (
    <form onSubmit={submit} className="flex flex-col gap-8">
      <div className="flex flex-col gap-2">
        <PasswordField
          ref={input}
          label={t("login.token.field")}
          value={token}
          readOnly={pending}
          onChange={setToken}
        />
        {error && (
          <p role="alert" className="text-11 text-alert-failure-text">
            {failureMessage(error, t)}
          </p>
        )}
      </div>
      <Button
        variant="ghost"
        className="self-start px-1 underline"
        onClick={() => ipc.openTarget(url)}
      >
        {t("login.token.create")}
      </Button>
      <Button type="submit" variant="primary" disabled={!token || pending}>
        {t("login.token.submit")}
      </Button>
    </form>
  );
}
