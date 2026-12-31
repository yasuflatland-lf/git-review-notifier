import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { reviewBellSvg } from "./artwork.mjs";

const assets = new URL("../../docs/ui/assets/", import.meta.url);
const source = readFileSync(new URL("review-bell.svg", assets), "utf8");
const output = new URL("review-bell-menu-bar.svg", assets);
const menuBar = reviewBellSvg(source, "mac");

if (process.argv.includes("--check")) {
  if (!existsSync(output) || readFileSync(output, "utf8") !== menuBar) {
    console.error(
      "review-bell-menu-bar.svg is missing or stale. Run node tools/review-bell/render.mjs.",
    );
    process.exitCode = 1;
  }
} else {
  writeFileSync(output, menuBar);
}
