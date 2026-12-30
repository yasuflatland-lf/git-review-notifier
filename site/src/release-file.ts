import { existsSync, lstatSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, extname, isAbsolute, join, resolve, sep } from "node:path";

// Astro bundles this module into a different directory. Vite supplies the site root there.
declare const __SITE_DIR__: string;
const site = typeof __SITE_DIR__ === "undefined" ? dirname(import.meta.dirname) : __SITE_DIR__;

export function releaseFilePath(file: string): string {
  if (!isAbsolute(file)) throw new Error("SITE_RELEASE_FILE must be an absolute path");

  const normalized = resolve(file);
  const prefixes: string[] = [];
  const canonicalPrefixes: string[] = [];
  for (const dir of [site, tmpdir(), process.env.RUNNER_TEMP]) {
    if (!dir || !isAbsolute(dir) || !existsSync(dir)) continue;
    const canonical = realpathSync.native(dir) + sep;
    prefixes.push(resolve(dir) + sep, canonical);
    canonicalPrefixes.push(canonical);
  }

  for (const prefix of prefixes) {
    if (normalized.startsWith(prefix)) {
      // lstat sees dangling symlinks, so realpath rejects them even before a write.
      const path = lstatSync(normalized, { throwIfNoEntry: false })
        ? realpathSync.native(normalized)
        : join(realpathSync.native(dirname(normalized)), basename(normalized));
      if (extname(path) !== ".json") throw new Error("SITE_RELEASE_FILE must be a .json file");

      for (const allowed of canonicalPrefixes) {
        if (path.startsWith(allowed)) return path;
      }
      break;
    }
  }
  throw new Error("SITE_RELEASE_FILE is outside the allowed directories");
}
