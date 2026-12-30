import { readFileSync } from "node:fs";
import type { InstallerLinks } from "./installers.ts";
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
