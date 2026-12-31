import { appendFileSync, readFileSync, writeFileSync } from "node:fs";
import { setTimeout } from "node:timers/promises";
import { releaseFilePath } from "./release-file.ts";
import { resolveInstallers } from "./releases.ts";
import { isHigherVersion, stableVersion } from "./version.ts";

type Release = {
  id: number;
  tag_name: string;
  draft: boolean;
  prerelease: boolean;
};

function isNewer(latest: Release, expected: Release): boolean {
  if (latest.draft !== false || latest.prerelease !== false) return false;
  const actual = stableVersion(latest.tag_name);
  const previous = stableVersion(expected.tag_name);
  return actual !== undefined && previous !== undefined && isHigherVersion(actual, previous);
}

function describe(release: Release): string {
  return `${release.tag_name} (ID ${release.id})`.replace(/[\r\n]/g, " ");
}

type Options = {
  expected?: Release;
  request: () => Promise<Response>;
  sleep: (ms: number) => Promise<void>;
  file: string;
  output: string;
};

export async function fetchRelease({ expected, request, sleep, file, output }: Options) {
  if (expected?.draft || expected?.prerelease) {
    appendFileSync(output, "publish=false\n");
    return;
  }

  for (let attempt = 1; ; attempt++) {
    const response = await request();
    if (!response.ok && (!expected || response.status !== 404)) {
      throw new Error(`Latest release lookup failed with HTTP ${response.status}`);
    }
    const latest: Release | undefined = response.ok ? await response.json() : undefined;
    if (latest && (!expected || latest.id === expected.id)) {
      resolveInstallers(latest);
      writeFileSync(releaseFilePath(file), JSON.stringify(latest));
      appendFileSync(output, "publish=true\n");
      return;
    }
    if (!expected) throw new Error("Missing latest release");
    if (latest && isNewer(latest, expected)) {
      console.log(`Skipping ${describe(expected)}, superseded by ${describe(latest)}`);
      appendFileSync(output, "publish=false\n");
      return;
    }
    if (attempt === 6) {
      const actual = latest ? describe(latest) : "no latest release (HTTP 404)";
      throw new Error(`Expected ${describe(expected)}, got ${actual}`);
    }
    await sleep(15_000);
  }
}

function required(name: string): string {
  const value = process.env[name];
  if (!value) throw new Error(`Missing ${name}`);
  return value;
}

if (import.meta.main) {
  const file = required("SITE_RELEASE_FILE");
  const api = process.env.GITHUB_API_URL ?? "https://api.github.com";
  const url = `${api}/repos/${required("GITHUB_REPOSITORY")}/releases/latest`;
  let expected: Release | undefined;
  if (required("GITHUB_EVENT_NAME") === "release") {
    expected = JSON.parse(readFileSync(required("GITHUB_EVENT_PATH"), "utf8")).release;
    if (!Number.isSafeInteger(expected?.id)) throw new Error("Missing release event ID");
  }
  await fetchRelease({
    expected,
    request: () => fetch(url, { headers: { Authorization: `Bearer ${required("GH_TOKEN")}` } }),
    sleep: setTimeout,
    file,
    output: required("GITHUB_OUTPUT"),
  });
}
