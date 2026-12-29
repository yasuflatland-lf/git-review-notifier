import { useT } from "@/i18n";
import type { AccountDto } from "@/ipc/generated/AccountDto";

export function Done({ account }: { account: AccountDto | null }) {
  const t = useT();
  return (
    <>
      {account && (
        <p className="wrap-anywhere text-15 font-semibold">
          {t("login.done", { login: account.login })}
        </p>
      )}
      <p>{t("login.organization")}</p>
      {navigator.userAgent.includes("Linux") && <p>{t("login.linux_tray")}</p>}
    </>
  );
}
