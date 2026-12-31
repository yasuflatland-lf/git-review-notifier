import { formatClockTime, type MessageKey } from "@/i18n";
import type { SyncStatusDto } from "@/ipc/generated/SyncStatusDto";
import type { UpdateDto } from "@/ipc/generated/UpdateDto";

export type BannerAction = { kind: "refresh" } | { kind: "logIn" } | { kind: "open"; url: string };

export type PanelBannerModel = {
  id: string;
  kind: "failure" | "notice";
  text: { key: MessageKey; params?: Record<string, string | number> };
  button?: { label: MessageKey; action: BannerAction };
};

const failureMessages = {
  offline: "banner.offline",
  gitHubFailing: "banner.github_failing",
  loginExpired: "banner.login_expired",
  loginRevoked: "banner.login_revoked",
  rateLimited: "banner.rate_limited",
} as const;

/** A sync failure wins over an available update. No failure and no update gives no banner. */
export function panelBanner(
  sync: SyncStatusDto,
  update: UpdateDto | null,
  locale: string,
): PanelBannerModel | undefined {
  const { failure } = sync;
  if (failure) {
    let button: PanelBannerModel["button"];
    if (failure.kind === "gitHubFailing") {
      button = { label: "banner.refresh", action: { kind: "refresh" } };
    } else if (failure.kind === "loginExpired" || failure.kind === "loginRevoked") {
      button = { label: "banner.log_in_again", action: { kind: "logIn" } };
    }
    return {
      kind: "failure",
      id: failure.kind,
      text: {
        key: failureMessages[failure.kind],
        params:
          failure.kind === "rateLimited"
            ? { time: formatClockTime(failure.reset, locale) }
            : undefined,
      },
      button,
    };
  }
  if (update) {
    return {
      kind: "notice",
      id: "update",
      text: { key: "banner.update_available", params: { version: update.version } },
      button: { label: "banner.download", action: { kind: "open", url: update.url } },
    };
  }
}
