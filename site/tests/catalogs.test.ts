import assert from "node:assert/strict";
import test from "node:test";
import type { Installer } from "../src/installers.ts";
import { type Copy, catalogs } from "../src/locales/index.ts";

function structure(copy: Copy) {
  return JSON.parse(JSON.stringify(copy, (_, value) => (typeof value === "string" ? "" : value)));
}

test("catalogs have identical keys, including nested examples", () => {
  assert.deepEqual(structure(catalogs.ja), structure(catalogs.en));
});

test("both catalogs name exactly the four installers", () => {
  const installers: Installer[] = ["intel", "linux", "silicon", "windows"];
  for (const { downloads } of Object.values(catalogs)) {
    assert.deepEqual(
      Object.keys(downloads)
        .filter((key) => key !== "title")
        .sort(),
      installers,
    );
  }
});
