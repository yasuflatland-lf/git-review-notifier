import { type FormEvent, useEffect, useRef, useState } from "react";
import { Button } from "@/components/Button";
import { FailureText } from "@/components/FailureText";
import { PasswordField } from "@/components/PasswordField";
import { useT } from "@/i18n";
import type { LoginErrorDto } from "@/ipc/generated/LoginErrorDto";
import type { LoginFailureDto } from "@/ipc/generated/LoginFailureDto";
import type { PermissionChoiceDto } from "@/ipc/generated/PermissionChoiceDto";
import { useIpc } from "@/ipc/IpcProvider";
import { send } from "@/ipc/send";

type Props = {
  choice: PermissionChoiceDto;
  pending: boolean;
  onPendingChange: (pending: boolean) => void;
  error: string | null;
  onError: (failure: LoginFailureDto | null) => void;
};

export function TokenLogin({ choice, error, onError, pending, onPendingChange }: Props) {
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
      <Button variant="ghost" size="lg" onClick={() => setOpen(true)}>
        {t("login.token.entry")}
      </Button>
    );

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
    <form onSubmit={submit} className="flex flex-col gap-21">
      <div className="flex flex-col gap-13">
        <div className="flex flex-col gap-2">
          <PasswordField
            ref={input}
            label={t("login.token.field")}
            value={token}
            readOnly={pending}
            onChange={setToken}
          />
          {error && <FailureText>{error}</FailureText>}
        </div>
        <Button variant="link" onClick={() => send(ipc.openTarget(choice.tokenUrl))}>
          {t("login.token.create")}
        </Button>
      </div>
      <Button type="submit" variant="primary" size="lg" disabled={!token || pending}>
        {t("login.token.submit")}
      </Button>
    </form>
  );
}
