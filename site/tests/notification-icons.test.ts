import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import test from "node:test";

test("the demo copies only the three notification drawings it uses, byte for byte", () => {
  const copies = new URL("../public/notifications/", import.meta.url);
  const originals = new URL("../../src-tauri/icons/notifications/", import.meta.url);
  const files = readdirSync(copies).sort();
  assert.deepEqual(files, ["mergeable.svg", "pull-request.svg", "reply.svg"]);
  for (const file of files) {
    assert.deepEqual(
      readFileSync(new URL(file, copies)),
      readFileSync(new URL(file, originals)),
      file,
    );
  }
});
