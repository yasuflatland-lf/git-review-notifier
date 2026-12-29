import type { Translator } from "@/i18n";
import type { LoginFailureDto } from "@/ipc/generated/LoginFailureDto";

export function failureMessage(failure: LoginFailureDto, t: Translator) {
  switch (failure.kind) {
    case "missingScope":
      return t("login.failed.missing_scope", {
        scope: t(
          failure.scope === "privateIncluded"
            ? "login.permission.private_scope"
            : "login.permission.public_scope",
        ),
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
