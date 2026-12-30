import assert from "node:assert/strict";
import test from "node:test";
import { getViteConfig } from "astro/config";
import { createServer } from "vite";
import type { InstallerLinks } from "../src/installers.ts";
import { catalogs } from "../src/locales/index.ts";
import { repo } from "../src/paths.ts";

const links = {
  silicon: new URL("https://example.test/arm64.dmg"),
  intel: new URL("https://example.test/x64.dmg"),
  windows: new URL("https://example.test/setup.exe"),
  linux: new URL("https://example.test/linux.AppImage"),
} satisfies InstallerLinks;

test("download links work without JavaScript in both languages", async (t) => {
  const config = getViteConfig({
    server: { middlewareMode: true, watch: null, hmr: false },
    optimizeDeps: { noDiscovery: true },
  });
  const vite = await config({ command: "serve", mode: "test" });
  // Skip the dev server middleware, which starts a background app during rendering.
  vite.plugins = vite.plugins?.filter(
    (plugin) => !(plugin && "name" in plugin && plugin.name === "astro:server"),
  );
  const server = await createServer(vite);
  t.after(() => server.close());
  const { experimental_AstroContainer } = await server.ssrLoadModule("astro/container");
  const container = await experimental_AstroContainer.create();
  const { default: Downloads } = await server.ssrLoadModule("/src/components/Downloads.astro");

  for (const copy of Object.values(catalogs)) {
    const html: string = await container.renderToString(Downloads, { props: { copy, links } });
    assert.doesNotMatch(html, /<script\b/i);
    const anchors = html.match(/<a\b[^>]*>/g) ?? [];
    assert.equal(anchors.length, 6);
    for (const [index, key] of (["silicon", "intel", "windows", "linux"] as const).entries()) {
      const { os, variant } = copy.downloads[key];
      const anchor: string = anchors[index];
      assert.ok(anchor.includes(`data-bundle="${key}"`));
      assert.ok(anchor.includes(`href="${links[key].href}"`));
      assert.ok(anchor.includes(`aria-label="${os} ${variant} ${copy.downloads.title}"`));
    }
    assert.ok(anchors[4].includes(`href="${repo}/releases/latest"`));
    assert.ok(anchors[5].includes(`href="${repo}#getting-started"`));
    assert.ok(html.includes(copy.install.warning));
  }
});
