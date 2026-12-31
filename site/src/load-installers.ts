import { readFileSync } from "node:fs";
import type { InstallerLinks } from "./installers.ts";
import { repo } from "./paths.ts";
import { releaseFilePath } from "./release-file.ts";
import { type Release, resolveRelease } from "./releases.ts";

export function loadRelease(file: string): Release {
  const source = readFileSync(releaseFilePath(file), "utf8");
  let release: unknown;
  try {
    release = JSON.parse(source);
  } catch (cause) {
    throw new Error(`Invalid JSON in ${file}`, { cause });
  }
  return resolveRelease(release);
}

export function loadInstallers(file: string): InstallerLinks {
  return loadRelease(file).installers;
}

export function buildInstallerLinks(env: NodeJS.ProcessEnv): InstallerLinks {
  const file = env.SITE_RELEASE_FILE;
  if (file !== undefined) {
    return loadInstallers(file);
  }
  if (env.SITE_PUBLISH === "1") {
    throw new Error("SITE_RELEASE_FILE is required when SITE_PUBLISH=1");
  }
  const latest = new URL(`${repo}/releases/latest`);
  return { silicon: latest, intel: latest, windows: latest, linux: latest };
}
