import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test, { type TestContext } from "node:test";

function build(t: TestContext, releaseFile?: string) {
  const outDir = mkdtempSync(join(tmpdir(), "latest-version-"));
  t.after(() => rmSync(outDir, { recursive: true, force: true }));
  const env = { ...process.env };
  delete env.SITE_PUBLISH;
  if (releaseFile === undefined) delete env.SITE_RELEASE_FILE;
  else env.SITE_RELEASE_FILE = releaseFile;

  const cwd = join(import.meta.dirname, "..");
  const astro = join(cwd, "node_modules/astro/bin/astro.mjs");
  execFileSync(process.execPath, [astro, "build", "--outDir", outDir], {
    cwd,
    env,
  });
  assert.ok(existsSync(join(outDir, "index.html")));
  return join(outDir, "latest.json");
}

test("the build writes the stable version from the release fixture", (t) => {
  const file = build(t, join(import.meta.dirname, "fixtures/release.json"));
  assert.equal(readFileSync(file, "utf8"), '{"format":1,"version":"1.2.3"}\n');
});

test("the build omits latest.json without SITE_RELEASE_FILE", (t) => {
  assert.equal(existsSync(build(t)), false);
});
