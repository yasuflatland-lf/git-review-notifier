export type Platform = "macos" | "windows" | "linux";

/** `macos` when the text contains `Macintosh` or `Mac OS X`, else `linux` when it contains `Linux`, else `windows`. */
export function platformOf(userAgent: string): Platform {
  if (userAgent.includes("Macintosh") || userAgent.includes("Mac OS X")) {
    return "macos";
  }
  return userAgent.includes("Linux") ? "linux" : "windows";
}

/** `platformOf(navigator.userAgent)`. */
export function currentPlatform(): Platform {
  return platformOf(navigator.userAgent);
}
