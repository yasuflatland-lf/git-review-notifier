import { useId } from "react";
import { Button } from "@/components/Button";
import { useT } from "@/i18n";
import type { AccessScopeDto } from "@/ipc/generated/AccessScopeDto";
import { useIpc } from "@/ipc/IpcProvider";

type Props = {
  scope: AccessScopeDto;
  onChange: (scope: AccessScopeDto) => void;
  onStart: () => void;
};

export function ChoosePermission({ scope, onChange, onStart }: Props) {
  const t = useT();
  const ipc = useIpc();
  const group = useId();
  const note = useId();
  return (
    <fieldset className="flex min-w-1 flex-col gap-13">
      <legend className="mb-13 font-semibold">{t("login.permission.title")}</legend>
      {(["privateIncluded", "publicOnly"] as const).map((choice) => {
        const includePrivate = choice === "privateIncluded";
        return (
          <div key={choice} className="flex flex-col gap-2">
            <label className="flex cursor-pointer items-center gap-8 font-medium">
              <input
                type="radio"
                name={group}
                value={choice}
                checked={scope === choice}
                aria-describedby={includePrivate ? note : undefined}
                onChange={() => onChange(choice)}
                className="size-13 shrink-0 accent-button-primary-bg"
              />
              {t(includePrivate ? "login.permission.private" : "login.permission.public")}{" "}
              <code className="ml-auto text-11 text-row-secondary-text">
                {t(
                  includePrivate
                    ? "login.permission.private_scope"
                    : "login.permission.public_scope",
                )}
              </code>
            </label>
            {includePrivate && (
              <p id={note} className="pl-21 text-11 text-row-secondary-text">
                {t("login.permission.write_access")}
              </p>
            )}
          </div>
        );
      })}
      <Button
        variant="primary"
        onClick={() => {
          onStart();
          void ipc.startLogin(scope);
        }}
      >
        {t("login.github")}
      </Button>
    </fieldset>
  );
}
