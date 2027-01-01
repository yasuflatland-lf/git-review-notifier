import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import test from "node:test";

test("the site logo and desktop icons match the approved app artwork", () => {
  const result = spawnSync(process.execPath, ["bundle.mjs", "--check"], {
    cwd: import.meta.dirname,
    encoding: "utf8",
  });
  assert.equal(result.status, 0, result.stderr);
});

for (const [name, size] of [
  ["32x32.png", 32],
  ["128x128.png", 128],
  ["128x128@2x.png", 256],
]) {
  test(`${name} is a ${size} pixel square with 8-bit RGBA channels`, () => {
    const png = readFileSync(new URL(`../../src-tauri/icons/${name}`, import.meta.url));
    assert.equal(png.readUInt32BE(16), size);
    assert.equal(png.readUInt32BE(20), size);
    assert.equal(png[24], 8);
    assert.equal(png[25], 6);
  });
}
