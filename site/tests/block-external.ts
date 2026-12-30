import type { BrowserContext } from "@playwright/test";

/** Abort every request that leaves the local preview, so that it counts as a failed request. */
export async function blockExternal(context: BrowserContext, baseURL: string | undefined) {
  const origin = new URL(baseURL ?? "").origin;
  await context.route("**/*", (route) =>
    new URL(route.request().url()).origin === origin ? route.continue() : route.abort(),
  );
}
