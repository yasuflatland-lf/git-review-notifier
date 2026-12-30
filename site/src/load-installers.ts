import { readFileSync } from "node:fs";
import { isAbsolute } from "node:path";
import type { InstallerLinks } from "./installers.ts";
import { repo } from "./paths.ts";
import { resolveInstallers } from "./releases.ts";

export function loadInstallers(file: string): InstallerLinks {
  const source = readFileSync(file, "utf8");
  let release: unknown;
  try {
    release = JSON.parse(source);
  } catch (cause) {
    throw new Error(`Invalid JSON in ${file}`, { cause });
  }
  return resolveInstallers(release);
}

export function buildInstallerLinks(env: NodeJS.ProcessEnv): InstallerLinks {
  const file = env.SITE_RELEASE_FILE;
  if (file !== undefined) {
    if (!isAbsolute(file)) throw new Error("SITE_RELEASE_FILE must be an absolute path");
    return loadInstallers(file);
  }
  if (env.SITE_PUBLISH === "1") {
    throw new Error("SITE_RELEASE_FILE is required when SITE_PUBLISH=1");
  }
  const latest = new URL(`${repo}/releases/latest`);
  return { silicon: latest, intel: latest, windows: latest, linux: latest };
}
