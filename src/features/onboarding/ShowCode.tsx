import { useEffect, useState } from "react";
import { Button } from "@/components/Button";
import { Caption } from "@/components/Caption";
import { ProgressMark } from "@/components/ProgressMark";
import { useT } from "@/i18n";
import type { LoginStateDto } from "@/ipc/generated/LoginStateDto";
import { useIpc } from "@/ipc/IpcProvider";
import { send } from "@/ipc/send";

type CodeState = Extract<LoginStateDto, { kind: "showingCode" }>;

export function ShowCode({ state }: { state: CodeState }) {
  const t = useT();
  const ipc = useIpc();
  const [now, setNow] = useState(Date.now);
  useEffect(() => {
    const interval = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(interval);
  }, []);
  const seconds = Math.max(0, Math.ceil((state.expiresAt - now) / 1000));
  const time = `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;

  async function copyAndOpen() {
    try {
      await navigator.clipboard.writeText(state.userCode);
    } catch {
      // The viewer can still type the code shown in the panel.
    }
    await ipc.openTarget(state.verificationUrl);
  }

  return (
    <>
      <div className="flex flex-col items-center gap-8">
        <Caption>{t("login.code.title")}</Caption>
        <code className="font-mono text-18 font-semibold">{state.userCode}</code>
        <Button variant="primary" size="lg" onClick={() => send(copyAndOpen())}>
          {t("login.code.copy")}
        </Button>
        <Caption className="tabular-nums">{t("login.code.time_left", { time })}</Caption>
      </div>
      <div className="flex flex-col items-center gap-8">
        <p className="flex items-center gap-5">
          <ProgressMark label={t("login.waiting")} />
          {t("login.waiting")}
        </p>
        <Button variant="ghost" onClick={() => send(ipc.cancelLogin())}>
          {t("login.cancel")}
        </Button>
      </div>
    </>
  );
}
