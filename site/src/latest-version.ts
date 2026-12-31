import { writeFileSync } from "node:fs";
import type { AstroIntegration } from "astro";
import { loadRelease } from "./load-installers.ts";

export function latestVersionBody(version: string): string {
  return `${JSON.stringify({ format: 1, version })}\n`;
}

export function latestVersionFile(env: NodeJS.ProcessEnv): AstroIntegration {
  return {
    name: "latest-version",
    hooks: {
      "astro:build:done": ({ dir }) => {
        const file = env.SITE_RELEASE_FILE;
        if (file !== undefined) {
          writeFileSync(new URL("latest.json", dir), latestVersionBody(loadRelease(file).version));
        }
      },
    },
  };
}
