import { defineConfig } from "@playwright/test";

const base = "/git-review-notifier/";
const baseURL = `http://127.0.0.1:4306${base}`;

export default defineConfig({
  testDir: "./tests",
  testMatch: ["product-page.spec.ts", "not-found.spec.ts"],
  use: { baseURL, browserName: "chromium", headless: true, serviceWorkers: "block" },
  webServer: {
    // Keep Astro in the foreground in agent shells so Playwright can stop it.
    command: "astro preview --host 127.0.0.1 --port 4306 --ignore-lock",
    env: { SITE_BASE: base },
    url: baseURL,
    reuseExistingServer: false,
  },
});
