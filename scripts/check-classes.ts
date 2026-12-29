import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

// Strip variants first, including selectors such as [&[data-open]]:.
const variant = /\[(?:[^\s[\]]|\[[^\s\]]*\])+\](?:\/[\w-]+)?:/g;
const arbitrary =
  /(?:-|[\w)\]]\/)(?:\[[^\s\]]+\]|\((?:[\w-]+:)?--[^\s)]+\))|(?<![\w-])\[[-\w]+:[^\s\]]+\]/;

export function arbitraryValueLines(source: string) {
  return source
    .split("\n")
    .flatMap((line, index) => (arbitrary.test(line.replace(variant, "")) ? [index + 1] : []));
}

if (import.meta.main) {
  for (const entry of readdirSync("src", { recursive: true, withFileTypes: true })) {
    if (!entry.isFile()) continue;
    const path = join(entry.parentPath, entry.name);
    for (const line of arbitraryValueLines(readFileSync(path, "utf8"))) {
      console.error(`${path}:${line} Use a theme token instead of an arbitrary Tailwind value.`);
      process.exitCode = 1;
    }
  }
}
