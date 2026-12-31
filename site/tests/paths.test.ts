import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";
import { repo } from "../src/paths.ts";

test("Node can read the repository URL outside Astro", () => {
  assert.equal(repo, "https://github.com/yasuflatland-lf/git-review-notifier");
});

test("site.css avoids root-relative URLs", () => {
  const css = readFileSync(new URL("../src/styles/site.css", import.meta.url), "utf8");
  assert.doesNotMatch(css, /\burl\(\s*["']?\/(?!\/)/i);
});

for (const setting of [undefined, "/git-review-notifier/", "/git-review-notifier"]) {
  test(`routes and assets with SITE_BASE=${setting}`, async (t) => {
    const previous = process.env.SITE_BASE;
    t.after(() => {
      if (previous === undefined) delete process.env.SITE_BASE;
      else process.env.SITE_BASE = previous;
    });
    if (setting === undefined) delete process.env.SITE_BASE;
    else process.env.SITE_BASE = setting;

    const { default: config } = await import(`../astro.config.ts?base=${setting}`);
    assert.equal(config.base, setting ?? "/");
    const server = await createServer({
      root: fileURLToPath(new URL("../", import.meta.url)),
      base: config.base,
      configFile: false,
      server: { middlewareMode: true, watch: null, hmr: false },
      optimizeDeps: { noDiscovery: true },
    });
    t.after(() => server.close());
    // Vite normally adds the trailing slash before loading modules.
    server.config.env.BASE_URL = config.base;
    const { sitePath } = await server.ssrLoadModule("/src/paths.ts");
    const base = setting ? "/git-review-notifier/" : "/";
    assert.equal(sitePath(""), base);
    assert.equal(sitePath("en/"), `${base}en/`);
    assert.equal(sitePath(`${base}en/`), `${base}en/`);
    for (const file of [
      "panel-ja.png",
      "panel-en.png",
      "notifications/pull-request.svg",
      "notifications/reply.svg",
      "notifications/mergeable.svg",
      "review-bell.svg",
      "review-bell-menu-bar.svg",
      "wallpaper.svg",
    ]) {
      const url = base + file;
      assert.equal(sitePath(file), url);
      assert.equal(sitePath(`//${file}`), url);
      assert.equal(sitePath(url), url);
    }
  });
}
