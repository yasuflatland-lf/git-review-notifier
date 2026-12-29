// @vitest-environment node
import { execFileSync } from "node:child_process";
import { resolve } from "node:path";
import { expect, test } from "vitest";
import biome from "../biome.json";
import vite from "../vite.config";

test("Biome and Vite ignore .superpowers", () => {
  expect.soft(biome.files.includes).toContain("!!.superpowers");
  expect(vite.server?.watch?.ignored).toContain(resolve(".superpowers"));
});

test("Vite preserves Rust diagnostics in the terminal", () => {
  expect(vite.clearScreen).toBe(false);
});

test("Git checks out source files with LF endings", () => {
  const attr = execFileSync("git", ["check-attr", "eol", "--", "src/main.tsx"]);
  expect(attr.toString().trim()).toBe("src/main.tsx: eol: lf");
});
