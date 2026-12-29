import type { Translator } from "@/i18n";
import type { LoginFailureDto } from "@/ipc/generated/LoginFailureDto";
import { scopeName } from "./scopeName";

export function failureMessage(failure: LoginFailureDto, t: Translator) {
  switch (failure.kind) {
    case "missingScope":
      return t("login.failed.missing_scope", {
        scope: scopeName(failure.scope, t),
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
