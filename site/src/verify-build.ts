import { readFileSync } from "node:fs";
import { join } from "node:path";
import { loadRelease } from "./load-installers.ts";
import { repo } from "./paths.ts";

function downloads(html: string): Set<string> {
  const urls = new Set<string>();
  const tags = /<!--|<([a-z][\w:-]*)/gi;
  // Match only at the cursor so quoted values stay intact, even across ">".
  const attribute = /\s*([^\s=/>]+)(?:\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+)))?/y;
  for (let tag = tags.exec(html); tag; tag = tags.exec(html)) {
    if (tag[0] === "<!--") {
      const end = html.indexOf("-->", tags.lastIndex);
      if (end === -1) break;
      tags.lastIndex = end + 3;
      continue;
    }

    const element = tag[1].toLowerCase();
    attribute.lastIndex = tags.lastIndex;
    let href: string | undefined;
    for (let attr = attribute.exec(html); attr; attr = attribute.exec(html)) {
      tags.lastIndex = attribute.lastIndex;
      const [, name, double, single, bare] = attr;
      if (name.toLowerCase() === "href") href ??= double ?? single ?? bare ?? "";
    }
    if (element === "a" && href?.startsWith(`${repo}/releases/download/`)) urls.add(href);
    if (element === "script" || element === "style") {
      const close = element === "script" ? /<\/script\s*>/gi : /<\/style\s*>/gi;
      close.lastIndex = tags.lastIndex;
      if (!close.exec(html)) break;
      tags.lastIndex = close.lastIndex;
    }
  }
  return urls;
}

function verifyLatestVersion(file: string, version: string) {
  const source = readFileSync(file, "utf8");
  let data: unknown;
  try {
    data = JSON.parse(source);
  } catch (cause) {
    throw new Error(`Invalid JSON in ${file}`, { cause });
  }
  if (
    typeof data !== "object" ||
    data === null ||
    Array.isArray(data) ||
    Object.keys(data).length !== 2 ||
    !("format" in data) ||
    !("version" in data)
  ) {
    throw new Error(`${file}: expected an object with exactly the keys format and version`);
  }
  if (data.format !== 1) throw new Error(`${file}: format must be the number 1`);
  if (data.version !== version) throw new Error(`${file}: expected version ${version}`);
}

export function verifyBuild(releaseFile: string, dist: string) {
  const { installers, version } = loadRelease(releaseFile);
  const expected = new Set(Object.values(installers).map((url) => url.href));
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
  verifyLatestVersion(join(dist, "latest.json"), version);
}

if (import.meta.main) {
  const [, , file, dist] = process.argv;
  if (!file || !dist)
    throw new Error("Usage: node site/src/verify-build.ts <release-file> <dist-dir>");
  verifyBuild(file, dist);
}
