import { execSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join, resolve } from "node:path";
import { reviewBellSvg } from "./artwork.mjs";

const root = resolve(import.meta.dirname, "../..");
const tauri = join(root, "src-tauri");
const { bundle } = JSON.parse(readFileSync(join(tauri, "tauri.conf.json"), "utf8"));
const source = readFileSync(join(root, "docs/ui/assets/review-bell.svg"), "utf8");
const check = process.argv.includes("--check");
const temp = mkdtempSync(join(tmpdir(), "review-bell-"));

try {
  const svg = join(temp, "icon.svg");
  writeFileSync(svg, reviewBellSvg(source, "app"));
  execSync(`pnpm tauri icon "${svg}" --output "${temp}"`, {
    cwd: root,
    stdio: "pipe",
  });

  for (const path of ["icons/icon.svg", ...bundle.icon]) {
    const expected = readFileSync(join(temp, basename(path)));
    const output = join(tauri, path);
    if (!check) {
      writeFileSync(output, expected);
    } else if (!existsSync(output) || !readFileSync(output).equals(expected)) {
      console.error(`Missing or stale: src-tauri/${path}`);
      process.exitCode = 1;
    }
  }
} finally {
  rmSync(temp, { recursive: true, force: true });
}
