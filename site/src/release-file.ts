import { lstatSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, extname, isAbsolute, join, relative, sep } from "node:path";

// Astro bundles this module into a different directory. Vite supplies the site root there.
declare const __SITE_DIR__: string;
const site = typeof __SITE_DIR__ === "undefined" ? dirname(import.meta.dirname) : __SITE_DIR__;

export function releaseFilePath(file: string): string {
  if (!isAbsolute(file)) throw new Error("SITE_RELEASE_FILE must be an absolute path");

  // lstat sees dangling symlinks, so realpath rejects them even before a write.
  const path = lstatSync(file, { throwIfNoEntry: false })
    ? realpathSync.native(file)
    : join(realpathSync.native(dirname(file)), basename(file));
  if (extname(path) !== ".json") throw new Error("SITE_RELEASE_FILE must be a .json file");

  for (const dir of [site, tmpdir(), process.env.RUNNER_TEMP]) {
    if (!dir) continue;
    const fromRoot = relative(realpathSync.native(dir), path);
    if (
      fromRoot &&
      !isAbsolute(fromRoot) &&
      fromRoot !== ".." &&
      !fromRoot.startsWith(`..${sep}`)
    ) {
      return path;
    }
  }
  throw new Error("SITE_RELEASE_FILE is outside the allowed directories");
}
