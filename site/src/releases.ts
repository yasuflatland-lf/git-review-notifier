import type { Installer, InstallerLinks } from "./installers.ts";
import { repo } from "./paths.ts";
import { isHigherVersion, stableVersion } from "./version.ts";

export type Release = { version: string; installers: InstallerLinks };

const suffix: Record<Installer, string> = {
  silicon: "aarch64.dmg",
  intel: "x64.dmg",
  windows: "x64-setup.exe",
  linux: "amd64.AppImage",
};

function isObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

export function resolveRelease(release: unknown): Release {
  if (!isObject(release)) throw new Error("Expected a release object");
  const { tag_name: tag, assets } = release;
  const prototype = Object.getPrototypeOf(release);
  if (prototype !== Object.prototype && prototype !== null) {
    throw new Error(
      `Expected a plain release object for ${typeof tag === "string" ? tag : "unknown tag"}`,
    );
  }
  const version = stableVersion(tag);
  if (version === undefined) {
    throw new Error(
      typeof tag === "string" ? `Invalid release tag ${tag}` : "Expected a release tag string",
    );
  }
  if (release.draft !== false) throw new Error(`${tag} draft must be false`);
  if (release.prerelease !== false) throw new Error(`${tag} prerelease must be false`);
  if (!Array.isArray(assets)) throw new Error(`${tag} requires an assets array`);

  const files: Record<string, unknown>[] = [];
  for (const asset of assets) {
    if (!isObject(asset) || typeof asset.name !== "string") {
      throw new Error(`${tag} requires a string name for each asset`);
    }
    files.push(asset);
  }

  // Published assets keep their filenames when GitHub moves the repository.
  const prefix = isHigherVersion(version, "0.7.0") ? "pr-nudger" : "git-review-notifier";

  function download(key: Installer): URL {
    const name = `${prefix}_${version}_${suffix[key]}`;
    const matches = files.filter((asset) => asset.name === name);
    const label = `${tag} ${key}`;
    if (matches.length === 0) throw new Error(`${label} installer is missing`);
    if (matches.length > 1) throw new Error(`${label} installer is duplicated`);
    const { state, size, browser_download_url } = matches[0];
    if (state !== "uploaded") throw new Error(`${label} installer is not uploaded`);
    if (typeof size !== "number" || !Number.isInteger(size) || size <= 0) {
      throw new Error(`${label} installer has an invalid size`);
    }
    if (browser_download_url !== `${repo}/releases/download/${tag}/${name}`) {
      throw new Error(`${label} installer has an invalid URL`);
    }
    return new URL(browser_download_url);
  }

  return {
    version,
    installers: {
      silicon: download("silicon"),
      intel: download("intel"),
      windows: download("windows"),
      linux: download("linux"),
    },
  };
}

export function resolveInstallers(release: unknown): InstallerLinks {
  return resolveRelease(release).installers;
}
