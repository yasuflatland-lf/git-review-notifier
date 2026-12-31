import { useId } from "react";
import { Button } from "@/components/Button";
import { Caption } from "@/components/Caption";
import { useT } from "@/i18n";
import type { AccessScopeDto } from "@/ipc/generated/AccessScopeDto";
import type { PermissionChoiceDto } from "@/ipc/generated/PermissionChoiceDto";

type Props = {
  choices: PermissionChoiceDto[];
  scope: AccessScopeDto;
  pending: boolean;
  onChange: (scope: AccessScopeDto) => void;
  onStart: () => void;
};

export function ChoosePermission({ choices, scope, pending, onChange, onStart }: Props) {
  const t = useT();
  const group = useId();
  const note = useId();
  return (
    <fieldset className="flex min-w-1 flex-col gap-21">
      <legend className="mb-8 font-semibold">{t("login.permission.title")}</legend>
      <div className="flex flex-col gap-13">
        {choices.map(({ scope: choice, scopeName }) => {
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
                <Caption as="code" weight="medium" className="ml-auto">
                  {scopeName}
                </Caption>
              </label>
              {includePrivate && (
                <Caption id={note} className="pl-21">
                  {t("login.permission.write_access")}
                </Caption>
              )}
            </div>
          );
        })}
      </div>
      <Button variant="primary" size="lg" disabled={pending} onClick={onStart}>
        {t("login.github")}
      </Button>
    </fieldset>
  );
}
