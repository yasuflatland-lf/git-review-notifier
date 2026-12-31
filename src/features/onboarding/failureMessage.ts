import type { Translator } from "@/i18n";
import type { LoginFailureDto } from "@/ipc/generated/LoginFailureDto";
import type { PermissionChoiceDto } from "@/ipc/generated/PermissionChoiceDto";

export function failureMessage(
  failure: LoginFailureDto,
  choices: PermissionChoiceDto[],
  t: Translator,
) {
  switch (failure.kind) {
    case "missingScope":
      return t("login.failed.missing_scope", {
        scope: choices.find((choice) => choice.scope === failure.scope)?.scopeName ?? "",
      });
    case "denied":
      return t("login.failed.denied");
    case "notConfigured":
      return t("login.failed.not_configured");
    case "offline":
      return t("login.failed.offline");
    case "unavailable":
      return t("login.failed.unavailable");
  }
}
