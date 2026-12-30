import assert from "node:assert/strict";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  realpathSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, relative, sep } from "node:path";
import test, { type TestContext } from "node:test";
import { fetchRelease } from "../src/fetch-release.ts";
import { loadInstallers } from "../src/load-installers.ts";
import { releaseFilePath } from "../src/release-file.ts";
import release from "./fixtures/release.json" with { type: "json" };

function directories(t: TestContext) {
  const root = mkdtempSync(join(tmpdir(), "release-"));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const temp = join(root, "temp");
  const runner = join(root, "runner");
  mkdirSync(temp);
  mkdirSync(runner);
  // Give each allowed directory its own tree, even on a GitHub runner.
  for (const [key, value] of Object.entries({ TMPDIR: temp, TEMP: temp, RUNNER_TEMP: runner })) {
    const previous = process.env[key];
    process.env[key] = value;
    t.after(() => {
      if (previous === undefined) delete process.env[key];
      else process.env[key] = previous;
    });
  }
  return { root, temp, runner };
}

test("accepts release files under the site, OS temp and runner temp directories", (t) => {
  const { temp, runner } = directories(t);
  const expected = loadInstallers(join(import.meta.dirname, "fixtures/release.json"));
  for (const dir of [temp, runner]) {
    const file = join(dir, "release.json");
    assert.equal(releaseFilePath(file), join(realpathSync(dir), "release.json"));
    writeFileSync(file, JSON.stringify(release));
    assert.deepEqual(loadInstallers(file), expected);
  }
});

test("a relative RUNNER_TEMP does not allow an outside file", (t) => {
  const { root } = directories(t);
  const outside = join(root, "release.json");
  writeFileSync(outside, JSON.stringify(release));
  process.env.RUNNER_TEMP = relative(process.cwd(), root);
  assert.throws(() => releaseFilePath(outside), /outside the allowed directories/);
});

test("a missing RUNNER_TEMP directory still allows files under the OS temp directory", (t) => {
  const { root, temp } = directories(t);
  process.env.RUNNER_TEMP = join(root, "missing");
  const file = join(temp, "release.json");
  assert.equal(releaseFilePath(file), join(realpathSync(temp), "release.json"));
});

test("rejects traversal, shared prefixes and symlinks outside the allowed directories", (t) => {
  const { root, temp } = directories(t);
  const outside = join(root, "release.json");
  writeFileSync(outside, JSON.stringify(release));
  const link = join(temp, "link.json");
  symlinkSync(outside, link);
  const parent = join(temp, "parent");
  symlinkSync(root, parent, "dir");
  mkdirSync(`${temp}-evil`);
  for (const file of [
    `${temp}${sep}..${sep}release.json`,
    join(`${temp}-evil`, "new.json"),
    link,
    join(parent, "new.json"),
  ]) {
    assert.throws(() => loadInstallers(file), /outside the allowed directories/);
  }
});

test("checks the extension of the symlink target", (t) => {
  const { temp } = directories(t);
  const target = join(temp, "release.txt");
  writeFileSync(target, JSON.stringify(release));
  const link = join(temp, "release.json");
  symlinkSync(target, link);
  assert.throws(() => loadInstallers(link), /must be a \.json file/);
});

test("fetch never writes outside the allowed directories, even through a dangling symlink", async (t) => {
  const { root, temp } = directories(t);
  const outside = join(root, "new.json");
  const link = join(temp, "link.json");
  symlinkSync(outside, link);
  const output = join(temp, "output");
  const save = (file: string) =>
    fetchRelease({
      file,
      output,
      request: async () => Response.json(release),
      sleep: async () => assert.fail("Unexpected retry"),
    });
  await assert.rejects(save(outside), /outside the allowed directories/);
  await assert.rejects(save(link), /ENOENT/);
  assert.equal(existsSync(outside), false);
  assert.equal(existsSync(output), false);
});
