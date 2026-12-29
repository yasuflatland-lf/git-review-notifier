import type { Translator } from "@/i18n";
import type { AccessScopeDto } from "@/ipc/generated/AccessScopeDto";

export function scopeName(scope: AccessScopeDto, t: Translator) {
  return t(
    scope === "privateIncluded"
      ? "login.permission.private_scope"
      : "login.permission.public_scope",
  );
}
