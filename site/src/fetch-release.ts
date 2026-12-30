import { appendFileSync, readFileSync, writeFileSync } from "node:fs";
import { setTimeout } from "node:timers/promises";
import { releaseFilePath } from "./release-file.ts";
import { resolveInstallers } from "./releases.ts";

type Release = {
  id: number;
  tag_name: string;
  draft: boolean;
  prerelease: boolean;
};

function isNewer(latest: Release, expected: Release): boolean {
  const stable = /^v(?:0|[1-9]\d*)(?:\.(?:0|[1-9]\d*)){2}$/;
  if (latest.draft !== false || latest.prerelease !== false) return false;
  if (!stable.test(latest.tag_name) || !stable.test(expected.tag_name)) return false;
  const actual = latest.tag_name.slice(1).split(".").map(BigInt);
  const previous = expected.tag_name.slice(1).split(".").map(BigInt);
  const index = actual.findIndex((part, i) => part !== previous[i]);
  return index !== -1 && actual[index] > previous[index];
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
