import { expect, test } from "@playwright/test";
import copy from "../src/locales/not-found.json" with { type: "json" };
import { repo } from "../src/paths.ts";
import { blockExternal } from "./block-external.ts";

const base = "/pr-nudger/";
const rows = [
  [copy.links.product, `${base}en/`],
  [copy.links.download, `${base}en/#download`],
  [copy.links.repo, repo],
] as const;

test.beforeEach(({ context, baseURL }) => blockExternal(context, baseURL));

for (const path of ["missing", "en/a/b", "en/missing/?q=1"]) {
  test(`${path} returns the 404 page with its assets`, async ({ page, baseURL }) => {
    const url = new URL(path, baseURL).href;
    const failures: string[] = [];
    page.on("requestfailed", (request) => failures.push(request.url()));
    page.on("response", (response) => {
      if (response.status() >= 400 && response.url() !== url) failures.push(response.url());
    });
    const response = await page.goto(path, { waitUntil: "networkidle" });

    expect(response?.status()).toBe(404);
    await expect(page).toHaveTitle("Page not found | PR Nudger");
    await expect(page.locator("html")).toHaveAttribute("lang", "en");
    await expect(page.getByRole("heading", { level: 1 })).toHaveText(copy.title);
    await expect(page.getByRole("main")).toContainText(copy.body);
    await expect(page.getByRole("main").getByText(copy.status, { exact: true })).toBeVisible();
    await expect(page.locator("main .desktop")).toHaveCSS(
      "background-image",
      /url\("?(data:image\/svg\+xml|.*wallpaper\.svg)/,
    );
    await expect(page.locator("script")).toHaveCount(0);
    expect(failures).toEqual([]);

    const links = page.getByRole("main").getByRole("link");
    await expect(links).toHaveCount(rows.length);
    for (const [index, [name, href]] of rows.entries()) {
      await expect(links.nth(index)).toHaveAccessibleName(name);
      await expect(links.nth(index)).toHaveAttribute("href", href);
    }
    // The logo and the GitHub icon are the only header links on this English-only page.
    const header = page.getByRole("banner").getByRole("link");
    await expect(header).toHaveCount(2);
    await expect(header.first()).toHaveAttribute("href", `${base}en/`);
    await expect(page.locator('link[rel="alternate"]')).toHaveCount(0);
  });
}

for (const width of [320, 375, 768, 1360]) {
  test(`404 page fits ${width}px`, async ({ page }) => {
    await page.setViewportSize({ width, height: 900 });
    await page.goto("missing");
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(
      width,
    );
    const panel = await page.locator(".not-found-panel").boundingBox();
    expect(panel?.width).toBe(Math.min(456, width - 32));
    const name = page.getByRole("banner").getByText("PR Nudger", { exact: true });
    await expect(name).toBeVisible();
    await expect(name).toBeInViewport({ ratio: 1 });
    expect(await name.evaluate((el) => el.scrollWidth <= el.clientWidth)).toBe(true);
  });
}

for (const [width, height] of [
  [667, 375],
  [1360, 1600],
]) {
  test(`404 page fills ${width}x${height} without overlap`, async ({ page }) => {
    await page.setViewportSize({ width, height });
    await page.goto("missing");
    const header = await page.getByRole("banner").boundingBox();
    const panel = await page.locator(".not-found-panel").boundingBox();
    const lastRow = await page.getByRole("main").getByRole("link").last().boundingBox();
    const footer = await page.getByRole("contentinfo").boundingBox();
    if (!header || !panel || !lastRow || !footer) throw new Error("Missing page section");
    expect(panel.y).toBeGreaterThanOrEqual(header.y + header.height);
    expect(lastRow.y + lastRow.height).toBeLessThanOrEqual(panel.y + panel.height);
    expect(footer.y).toBeGreaterThanOrEqual(panel.y + panel.height);
    const bottom = await page.evaluate(() => document.documentElement.scrollHeight);
    expect(Math.round(footer.y + footer.height)).toBe(bottom);
    if (height === 1600) expect(bottom).toBe(height);
  });
}

test("404 page rows follow the header in tab order", async ({ page }) => {
  await page.goto("missing");
  await page.getByRole("banner").getByRole("link").last().focus();
  for (const [name] of rows) {
    await page.keyboard.press("Tab");
    await expect(page.getByRole("main").getByRole("link", { name, exact: true })).toBeFocused();
  }
});

test("404 page links open the English page and its downloads", async ({ page, baseURL }) => {
  await page.goto("en/a/b");
  await page.getByRole("link", { name: copy.links.product, exact: true }).click();
  await page.waitForURL(new URL("en/", baseURL).href);
  await page.goto("en/a/b");
  await page.getByRole("link", { name: copy.links.download, exact: true }).click();
  await page.waitForURL(new URL("en/#download", baseURL).href);
  await expect(page.locator("#install-title")).toBeInViewport();
});
