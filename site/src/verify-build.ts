import { readFileSync } from "node:fs";
import { join } from "node:path";
import { loadInstallers } from "./load-installers.ts";
import { repo } from "./paths.ts";

function downloads(html: string): Set<string> {
  const urls = new Set<string>();
  // Skip comments and raw text. Keep quoted attribute values together, even across ">".
  const tags =
    /<!--[\s\S]*?-->|<(script|style)\b[^>]*>[\s\S]*?<\/\1\s*>|<([a-z][\w:-]*)((?:[^"'>]|"[^"]*"|'[^']*')*)>/gi;
  const attributes = /([^\s=/>]+)(?:\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+)))?/g;
  for (const tag of html.matchAll(tags)) {
    if (tag[2]?.toLowerCase() !== "a") continue;
    for (const [, name, double, single, bare] of tag[3].matchAll(attributes)) {
      if (name.toLowerCase() !== "href") continue;
      const href = double ?? single ?? bare;
      if (href?.startsWith(`${repo}/releases/download/`)) urls.add(href);
      break;
    }
  }
  return urls;
}

export function verifyBuild(releaseFile: string, dist: string) {
  const expected = new Set(Object.values(loadInstallers(releaseFile)).map((url) => url.href));
  for (const page of ["index.html", "en/index.html"]) {
    const file = join(dist, page);
    const actual = downloads(readFileSync(file, "utf8"));
    const missing = expected.difference(actual);
    const unexpected = actual.difference(expected);
    if (missing.size || unexpected.size) {
      throw new Error(
        `${file}: missing [${[...missing].join(", ")}], unexpected [${[...unexpected].join(", ")}]`,
      );
    }
  }
}

if (import.meta.main) {
  const [, , file, dist] = process.argv;
  if (!file || !dist)
    throw new Error("Usage: node site/src/verify-build.ts <release-file> <dist-dir>");
  verifyBuild(file, dist);
}
