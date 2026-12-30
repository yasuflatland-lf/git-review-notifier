import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test, { type TestContext } from "node:test";
import { verifyBuild } from "../src/verify-build.ts";
import release from "./fixtures/release.json" with { type: "json" };

const urls = release.assets.slice(0, 4).map((asset) => asset.browser_download_url);
const html = urls.map((url) => `<a class="installer" href="${url}">Download</a>`).join("");

function build(t: TestContext) {
  const dir = mkdtempSync(join(tmpdir(), "verify-"));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const file = join(dir, "release.json");
  const dist = join(dir, "dist");
  mkdirSync(join(dist, "en"), { recursive: true });
  const pages = ["index.html", "en/index.html"].map((path) => join(dist, path));
  writeFileSync(file, JSON.stringify(release));
  for (const page of pages) writeFileSync(page, html);
  return { file, pages, check: () => verifyBuild(file, dist) };
}

test("both pages must switch all four links when the release file changes", (t) => {
  const { file, pages, check } = build(t);
  check();
  const next = (value: string) => value.replaceAll("1.2.3", "10.0.24");
  writeFileSync(file, next(JSON.stringify(release)));
  assert.throws(check, /missing.*v10\.0\.24.*unexpected.*v1\.2\.3/);
  for (const page of pages) writeFileSync(page, next(html));
  check();
  for (const page of pages) {
    for (const old of urls) {
      writeFileSync(page, next(html).replace(next(old), old));
      assert.throws(check, (error: Error) =>
        [page, next(old), old].every((part) => error.message.includes(part)),
      );
    }
    writeFileSync(page, `${next(html)}<a href='${urls[0]}'>Old</a>`);
    assert.throws(check, /unexpected.*v1\.2\.3/);
    writeFileSync(page, next(html));
  }
});

test("only anchor href attributes count", (t) => {
  const { pages, check } = build(t);
  const url = urls[0];
  writeFileSync(
    pages[1],
    `${html.replace(url, "#")}
    <a data-href="${url}" title="x > y href='${url}'">${url}</a>
    <link href="${url}"><!-- <a href="${url}"> -->
    <style>/* <a href="${url}"> */</style>
    <script title="x > y">const text = '<a href="${url}">';</script>`,
  );
  assert.throws(check, /en\/index.html.*missing.*aarch64/);
  writeFileSync(
    pages[1],
    `${html.replace(`href="${url}"`, `HREF = '${url}'`)}<a href="/">Home</a>`,
  );
  check();
});
