import assert from "node:assert/strict";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { buildInstallerLinks, loadInstallers } from "../src/load-installers.ts";
import { repo } from "../src/paths.ts";
import { resolveInstallers, resolveRelease } from "../src/releases.ts";
import release from "./fixtures/release.json" with { type: "json" };

const expected = {
  silicon: new URL(
    "https://github.com/yasuflatland-lf/pr-nudger/releases/download/v1.2.3/pr-nudger_1.2.3_aarch64.dmg",
  ),
  intel: new URL(
    "https://github.com/yasuflatland-lf/pr-nudger/releases/download/v1.2.3/pr-nudger_1.2.3_x64.dmg",
  ),
  windows: new URL(
    "https://github.com/yasuflatland-lf/pr-nudger/releases/download/v1.2.3/pr-nudger_1.2.3_x64-setup.exe",
  ),
  linux: new URL(
    "https://github.com/yasuflatland-lf/pr-nudger/releases/download/v1.2.3/pr-nudger_1.2.3_amd64.AppImage",
  ),
};

test("resolves the release version and installer links together", () => {
  assert.deepEqual(resolveRelease(release), { version: "1.2.3", installers: expected });
});

test("keeps published installer names under the renamed repository through v0.7.0", () => {
  function published(version: string) {
    const rename = (value: string) =>
      value.replaceAll("1.2.3", version).replace("pr-nudger_", "git-review-notifier_");
    const assets = release.assets.map((asset) => ({
      ...asset,
      name: rename(asset.name),
      browser_download_url: rename(asset.browser_download_url),
    }));
    return { ...release, tag_name: `v${version}`, assets };
  }

  const installers = resolveInstallers(published("0.7.0"));
  assert.equal(
    installers.silicon.href,
    `${repo}/releases/download/v0.7.0/git-review-notifier_0.7.0_aarch64.dmg`,
  );
  assert.throws(() => resolveInstallers(published("0.7.1")), /installer is missing/);
});

test("loads the four installers alongside MSI, DEB, RPM and macOS tarballs", () => {
  const file = fileURLToPath(new URL("./fixtures/release.json", import.meta.url));
  assert.deepEqual(loadInstallers(file), expected);
  assert.deepEqual(buildInstallerLinks({ SITE_RELEASE_FILE: file }), expected);
  assert.deepEqual(buildInstallerLinks({ SITE_RELEASE_FILE: file, SITE_PUBLISH: "1" }), expected);
});

test("only local builds may omit the release file", () => {
  const latest = new URL(`${repo}/releases/latest`);
  assert.deepEqual(buildInstallerLinks({}), {
    silicon: latest,
    intel: latest,
    windows: latest,
    linux: latest,
  });
  assert.throws(() => buildInstallerLinks({ SITE_PUBLISH: "1" }), /SITE_RELEASE_FILE is required/);
});

test("a supplied release file must be absolute, readable and valid", () => {
  for (const SITE_PUBLISH of [undefined, "1"]) {
    const build = (SITE_RELEASE_FILE: string) =>
      buildInstallerLinks({ SITE_PUBLISH, SITE_RELEASE_FILE });
    assert.throws(() => build("tests/fixtures/release.json"), /absolute path/);
    assert.throws(() => build(join(import.meta.dirname, "missing.json")), /ENOENT/);
    assert.throws(() => build(import.meta.filename), /must be a \.json file/);
  }
});

test("resolves another version with the assets in reverse order", () => {
  const assets = release.assets.toReversed().map((asset) => ({
    ...asset,
    name: asset.name.replace("1.2.3", "10.0.24"),
    browser_download_url: asset.browser_download_url.replaceAll("1.2.3", "10.0.24"),
  }));
  assert.deepEqual(resolveInstallers({ ...release, tag_name: "v10.0.24", assets }), {
    silicon: new URL(
      "https://github.com/yasuflatland-lf/pr-nudger/releases/download/v10.0.24/pr-nudger_10.0.24_aarch64.dmg",
    ),
    intel: new URL(
      "https://github.com/yasuflatland-lf/pr-nudger/releases/download/v10.0.24/pr-nudger_10.0.24_x64.dmg",
    ),
    windows: new URL(
      "https://github.com/yasuflatland-lf/pr-nudger/releases/download/v10.0.24/pr-nudger_10.0.24_x64-setup.exe",
    ),
    linux: new URL(
      "https://github.com/yasuflatland-lf/pr-nudger/releases/download/v10.0.24/pr-nudger_10.0.24_amd64.AppImage",
    ),
  });
});

test("distinguishes malformed JSON from an invalid release", (t) => {
  const dir = mkdtempSync(join(tmpdir(), "installers-"));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const file = join(dir, "broken.json");
  writeFileSync(file, "{");
  assert.throws(
    () => loadInstallers(file),
    (error: Error) => error.message.includes(`Invalid JSON in ${file}`),
  );
  writeFileSync(file, "{}");
  assert.throws(() => loadInstallers(file), /release tag/);
});

test("requires a plain release object", () => {
  for (const value of [null, 1, "release", [], new Date()]) {
    assert.throws(() => resolveInstallers(value), /object/);
  }
});

test("requires a stable release tag", () => {
  for (const tag_name of [
    "",
    "1.2.3",
    "v1.2",
    "v01.2.3",
    "v1.02.3",
    "v1.2.03",
    "v1.2.3-rc.1",
    "v1.2.3+build",
  ]) {
    assert.throws(
      () => resolveInstallers({ ...release, tag_name }),
      (error: Error) => error.message.includes("tag") && error.message.includes(tag_name),
    );
  }
  assert.throws(() => resolveInstallers({ ...release, tag_name: undefined }), /tag/);
});

for (const flag of ["draft", "prerelease"]) {
  test(`requires ${flag} to be false`, () => {
    for (const value of [true, undefined, "false"]) {
      assert.throws(
        () => resolveInstallers({ ...release, [flag]: value }),
        new RegExp(`v1\\.2\\.3.*${flag}`),
      );
    }
  });
}

test("requires an array of named assets", () => {
  for (const assets of [undefined, {}, [null], [{}], [{ name: 1 }]]) {
    assert.throws(() => resolveInstallers({ ...release, assets }), /v1\.2\.3.*asset/);
  }
});

for (const [key, url] of Object.entries(expected)) {
  const asset = release.assets.find((a) => a.browser_download_url === url.href);
  assert.ok(asset);
  const others = release.assets.filter((a) => a !== asset);
  const problem = new RegExp(`v1\\.2\\.3.*${key}`);

  test(`rejects missing and duplicate ${key} assets regardless of state`, () => {
    for (const assets of [
      others,
      [...release.assets, asset],
      [...release.assets, { ...asset, state: "new" }],
    ]) {
      assert.throws(() => resolveInstallers({ ...release, assets }), problem);
    }
  });

  const invalid = {
    empty: { size: 0 },
    negative: { size: -1 },
    fractional: { size: 1.5 },
    unuploaded: { state: "new" },
    version: { browser_download_url: url.href.replace("v1.2.3", "v1.2.4") },
    host: { browser_download_url: url.href.replace("github.com", "example.com") },
    repository: { browser_download_url: url.href.replace("/pr-nudger/", "/other/") },
    scheme: { browser_download_url: url.href.replace("https:", "http:") },
    filename: { browser_download_url: `${url.href}.bak` },
    query: { browser_download_url: `${url.href}?download=1` },
    fragment: { browser_download_url: `${url.href}#file` },
  };
  for (const [reason, change] of Object.entries(invalid)) {
    test(`rejects invalid ${key} asset (${reason})`, () => {
      const assets = [...others, { ...asset, ...change }];
      assert.throws(() => resolveInstallers({ ...release, assets }), problem);
    });
  }
}
