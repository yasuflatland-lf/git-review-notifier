import { useT } from "@/i18n";
import type { AccountDto } from "@/ipc/generated/AccountDto";
import { currentPlatform } from "@/lib/platform";

export function Done({ account }: { account: AccountDto | null }) {
  const t = useT();
  return (
    <div className="flex flex-col gap-21">
      {account && (
        <p className="wrap-anywhere text-15 font-semibold">
          {t("login.done", { login: account.login })}
        </p>
      )}
      <p>{t("login.organization")}</p>
      {currentPlatform() === "linux" && <p>{t("login.linux_tray")}</p>}
    </div>
  );
}
