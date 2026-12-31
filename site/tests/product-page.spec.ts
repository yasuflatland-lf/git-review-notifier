import { readFileSync } from "node:fs";
import { test as base, expect, type Page } from "@playwright/test";
import { type Copy, catalogs } from "../src/locales/index.ts";
import { repo } from "../src/paths.ts";
import { blockExternal } from "./block-external.ts";
import release from "./fixtures/release.json" with { type: "json" };

const test = base.extend({
  page: async ({ page, context, baseURL }, use) => {
    const failures: string[] = [];
    await blockExternal(context, baseURL);
    context.on("requestfailed", (request) => failures.push(request.url()));
    context.on("response", (response) => {
      if (response.status() >= 400) failures.push(`${response.status()} ${response.url()}`);
    });
    await use(page);
    expect(failures).toEqual([]);
  },
});

async function checkInstallers(page: Page, copy: Copy) {
  await expect(page.locator("a[data-bundle]")).toHaveCount(4);
  const suffixes = {
    silicon: "aarch64.dmg",
    intel: "x64.dmg",
    windows: "x64-setup.exe",
    linux: "amd64.AppImage",
  };
  for (const key of ["silicon", "intel", "windows", "linux"] as const) {
    const asset = release.assets.find(({ name }) => name.endsWith(suffixes[key]));
    if (!asset) throw new Error(`Missing ${key} fixture`);
    const link = page.locator(`a[data-bundle="${key}"]`);
    const { os, variant } = copy.downloads[key];
    await expect(link).toHaveAccessibleName(`${os} ${variant} ${copy.downloads.title}`);
    await expect(link).toHaveAttribute("href", asset.browser_download_url);
  }
}

async function checkNotificationIcon(page: Page, name: string) {
  const icon = page.locator("[data-demo] img[data-icon]");
  const src = `/git-review-notifier/notifications/${name}.svg`;
  await expect(icon).toHaveAttribute("alt", "");
  await expect(icon).toHaveAttribute("src", src);
  await expect(icon).toHaveJSProperty("currentSrc", new URL(src, page.url()).href);
  await expect(icon).toHaveJSProperty("complete", true);
  await expect(icon).not.toHaveJSProperty("naturalWidth", 0);
}

const routes = { ja: "./", en: "en/" };
for (const lang of ["ja", "en"] as const) {
  const copy = catalogs[lang];
  const path = routes[lang];

  test(`${lang} header follows the viewport`, async ({ page }) => {
    await page.goto(path);
    const links = page.getByRole("banner").getByRole("link");
    for (const [width, inset] of [
      [320, 16],
      [768, 32],
      [1040, 48],
      [1440, 48],
      [1920, 48],
    ] as const) {
      await page.setViewportSize({ width, height: 900 });
      const logo = await links.first().boundingBox();
      const github = await links.last().boundingBox();
      if (!logo || !github) throw new Error("Missing header link");
      expect(logo.x, `${width}px`).toBe(inset);
      expect(github.x + github.width, `${width}px`).toBe(width - inset);
    }
  });

  test(`${lang} hero alignment`, async ({ page }) => {
    await page.goto(path);
    for (const width of [320, 393, 600, 767, 768, 1360]) {
      await page.setViewportSize({ width, height: 900 });
      const { left, right, rows } = await page.locator(".intro").evaluate((intro) => {
        const box = intro.getBoundingClientRect();
        const style = getComputedStyle(intro);
        const rows: { left: number; right: number; bottom: number }[] = [];
        const range = document.createRange();
        for (const element of intro.querySelectorAll("h1 span, p span, a")) {
          range.selectNodeContents(element);
          const rects = (element.matches("a") ? element : range).getClientRects();
          for (const { left, right, top, bottom, width } of rects) {
            if (!width) continue;
            const row = rows.at(-1);
            if (row && top < row.bottom) {
              row.left = Math.min(row.left, left);
              row.right = Math.max(row.right, right);
            } else {
              rows.push({ left, right, bottom });
            }
          }
        }
        return {
          left: box.left + Number.parseFloat(style.paddingLeft),
          right: box.right - Number.parseFloat(style.paddingRight),
          rows,
        };
      });
      expect(rows.length).toBeGreaterThanOrEqual(3);
      for (const row of rows) {
        const offset = width < 768 ? (row.left + row.right - left - right) / 2 : row.left - left;
        expect(Math.abs(offset), `${width}px`).toBeLessThanOrEqual(1);
      }
    }
  });

  for (const width of [320, 375, 768, 1360]) {
    test(`${lang} at ${width}px`, async ({ page, baseURL }) => {
      await page.setViewportSize({ width, height: 900 });
      await page.goto(path);
      await expect(page.locator("html")).toHaveAttribute("lang", lang);
      await expect(page.locator("h1 span")).toHaveText(copy.hero.headline);
      await expect(page.locator(".intro p")).toHaveText(copy.hero.intro);
      await expect(page.locator("#group-title")).toHaveText(copy.grouping.title);
      await expect(page.locator("#demo-title")).toHaveText(copy.demo.title);
      await expect(page.locator("#install-title")).toHaveText(
        copy.install.title.replace("{name}", copy.name),
      );
      const download = page.locator('.intro a[href="#download"]');
      await expect(download).toHaveCount(1);
      await expect(download).toHaveAccessibleName(copy.downloads.title);
      await checkInstallers(page, copy);
      await expect(page.locator("footer")).toContainText(copy.copyright);
      await expect(
        page.getByRole("contentinfo").getByRole("link", { name: copy.license }),
      ).toHaveAttribute("href", `${repo}/blob/main/LICENSE`);

      await expect(page.getByAltText(copy.hero.panel)).toBeVisible();
      expect(
        await page
          .locator("img")
          .evaluateAll((images: HTMLImageElement[]) =>
            images
              .filter((image) => !image.complete || !image.naturalWidth)
              .map((image) => image.src),
          ),
      ).toEqual([]);
      expect(
        await page.evaluate(() =>
          [...document.styleSheets].some((sheet) => sheet.href && sheet.cssRules.length),
        ),
      ).toBe(true);
      await expect(page.locator(".scene .desktop")).toHaveCSS(
        "background-image",
        /url\("?(data:image\/svg\+xml|.*wallpaper\.svg)/,
      );
      expect(
        await page
          .locator('a[href^="#"]')
          .evaluateAll((links: HTMLAnchorElement[]) =>
            links
              .map((link) => link.hash)
              .filter((hash) => !document.getElementById(hash.slice(1))),
          ),
      ).toEqual([]);
      expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(
        width,
      );

      for (const next of [lang === "ja" ? "en" : "ja", lang] as const) {
        const link = page.locator(`header a[hreflang="${next}"]`);
        await expect(link).toHaveText(catalogs[next].language);
        await link.click();
        await page.waitForURL(new URL(routes[next], baseURL).href);
        await expect(page.locator("h1 span")).toHaveText(catalogs[next].hero.headline);
      }
    });
  }

  for (const width of [393, 1360]) {
    test(`${lang} download icons and labels align at ${width}px`, async ({ page }) => {
      await page.setViewportSize({ width, height: 900 });
      await page.goto(path);
      const buttons = page.locator("a[data-bundle]");
      await expect(buttons).toHaveCount(4);
      for (const selector of ["svg:visible", "span:visible:not(:has(span))"]) {
        const offsets = await buttons.locator(selector).evaluateAll((elements) =>
          elements.map((element) => {
            const button = element.closest("a");
            if (!button) throw new Error("Missing download button");
            const range = document.createRange();
            range.selectNodeContents(element);
            const content = element instanceof SVGElement ? element : range;
            return content.getBoundingClientRect().left - button.getBoundingClientRect().left;
          }),
        );
        expect(offsets).toHaveLength(4);
        expect(Math.max(...offsets) - Math.min(...offsets)).toBeLessThan(1);
      }
    });
  }

  test.describe(`${lang} without JavaScript`, () => {
    test.use({ javaScriptEnabled: false });

    test("link previews use the app icon", async ({ page }) => {
      await page.goto(path);
      const published = "https://yasuflatland-lf.github.io/git-review-notifier/";
      const meta = await page
        .locator("head meta[content]")
        .evaluateAll((tags: HTMLMetaElement[]) =>
          Object.fromEntries(
            tags.map((tag) => [tag.getAttribute("property") ?? tag.name, tag.content]),
          ),
        );
      expect(meta["og:image"]?.startsWith(published)).toBe(true);
      expect(meta["twitter:image"]).toBe(meta["og:image"]);
      expect(meta["twitter:card"]).toBe("summary");
      expect(meta["twitter:title"]).toBe(meta["og:title"]);
      expect(meta["twitter:description"]).toBe(copy.description);
      expect(meta["og:url"]).toBe(new URL(path, published).href);
      expect(meta["og:title"]).toBe(await page.title());
      expect(meta["og:description"]).toBe(copy.description);

      const image = new URL(meta["og:image"]);
      const response = await page.request.get(image.pathname);
      expect(response.ok()).toBe(true);
      const icon = new URL("../../src-tauri/icons/128x128@2x.png", import.meta.url);
      expect(await response.body()).toEqual(readFileSync(icon));
    });

    test("grouping link opens on a white card", async ({ page }) => {
      await page.goto(`${path}#group-settings`);
      const card = page.locator("#group-settings");
      await expect(card).toHaveCSS("background-color", "rgb(255, 255, 255)");
    });

    test("static installer links and initial notification", async ({ page }) => {
      await page.goto(path);
      await checkInstallers(page, copy);
      await checkNotificationIcon(page, "pull-request");
    });
  });

  test(`${lang} grouping highlights and pattern keys`, async ({ page }) => {
    await page.goto(path);
    const card = page.locator("#group-settings");
    const key = card.locator("b").first();
    const band = page.locator(".group-band");
    await expect(band).toHaveCSS("background-image", /radial-gradient/);
    await expect(page.locator(".group-copy")).toHaveCSS("background-color", "rgba(0, 0, 0, 0)");
    await expect(page.locator(".group-list")).toHaveCSS("background-color", "rgb(255, 255, 255)");
    await card.hover();
    await expect(card).toHaveCSS("background-color", "rgba(255, 255, 255, 0.5)");
    await expect(key).toHaveCSS("background-color", "rgb(240, 226, 247)");
    await card.click();
    await card.hover();
    await expect(card).toHaveCSS("background-color", "rgb(255, 255, 255)");
    await expect(key).toHaveCSS("background-color", "rgb(240, 226, 247)");
    await page.emulateMedia({ forcedColors: "active" });
    for (const width of [375, 1280]) {
      await page.setViewportSize({ width, height: 900 });
      await expect(band).toHaveCSS("background-image", "none");
    }
    await expect(card).toHaveCSS("outline-style", "dashed");
    await page.keyboard.press("Enter");
    await expect(card).toHaveCSS("outline-style", "solid");
    await page.emulateMedia({ forcedColors: "none" });
    await page.goto("about:blank");
    await page.goto(`${path}#group-settings`);
    await expect(card).toHaveAttribute("aria-current", "location");
    await expect(card).toHaveCSS("background-color", "rgb(255, 255, 255)");
  });

  test(`${lang} grouping band spans the viewport`, async ({ page }) => {
    await page.goto(path);
    const band = page.locator(".group-band");
    const columns = page.locator(".group-inner");
    const example = page.locator(".group-list");
    for (const [width, bandPadding, cardPadding, gap] of [
      [320, "34px", "21px", "34px"],
      [375, "34px", "21px", "34px"],
      [780, "34px", "21px", "34px"],
      [781, "55px", "21px", "34px"],
      [1000, "55px", "21px", "34px"],
      [1001, "55px", "34px", "55px"],
      [1440, "55px", "34px", "55px"],
      [1920, "55px", "34px", "55px"],
    ] as const) {
      await page.setViewportSize({ width, height: 900 });
      const box = await band.boundingBox();
      const inner = await columns.boundingBox();
      if (!box || !inner) throw new Error("Missing grouping band");
      expect([box.x, box.width], `${width}px`).toEqual([0, width]);
      expect(inner.width, `${width}px`).toBeLessThanOrEqual(1080);
      expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(width);
      await expect(band).toHaveCSS("padding-top", bandPadding);
      await expect(band).toHaveCSS("padding-bottom", bandPadding);
      await expect(page.locator("#for-you")).toHaveCSS("padding", cardPadding);
      await expect(example).toHaveCSS("padding", cardPadding);
      await expect(columns).toHaveCSS("column-gap", gap);
    }
  });

  test(`${lang} grouping band grows with the example`, async ({ page }) => {
    // One column, so the example alone decides how much the band grows.
    await page.setViewportSize({ width: 375, height: 900 });
    await page.goto(path);
    const measure = async () => {
      const band = await page.locator(".group-band").boundingBox();
      const example = await page.locator(".group-list").boundingBox();
      if (!band || !example) throw new Error("Missing grouping band");
      const below = band.y + band.height - example.y - example.height;
      return { height: band.height, below: Math.round(below) };
    };
    const closed = await measure();
    await page.locator(".group-row summary").last().click();
    const open = await measure();
    expect(open.height).toBeGreaterThan(closed.height);
    expect([closed.below, open.below]).toEqual([34, 34]);
  });

  test(`${lang} keyboard grouping and reduced motion`, async ({ page }) => {
    await page.goto(path);
    const pulse = () =>
      page
        .locator(".topic-link .topic-number")
        .evaluateAll((numbers) =>
          numbers.map((number) => getComputedStyle(number, "::after").animationName),
        );
    for (const animation of await pulse()) expect(animation).toContain("topic-pulse");
    await page.emulateMedia({ reducedMotion: "reduce" });
    expect(await pulse()).toEqual(["none", "none", "none"]);
    for (const id of ["for-you", "by-repository", "group-settings"]) {
      const card = page.locator(`#${id}`);
      const marker = page.locator(`#example-${id}`);
      await card.press("Enter");
      await expect(marker).toBeFocused();
      await expect(marker).toHaveAttribute("aria-current", "location");
      await page.keyboard.press("Enter");
      await expect(card).toBeFocused();
      await expect(card).toHaveAttribute("aria-current", "location");
    }
  });

  test(`${lang} notification sequence`, async ({ page }) => {
    await page.goto(path);
    const demo = page.locator("[data-demo]");
    const icons = ["pull-request", "pull-request", "reply", "mergeable"];
    for (const [index, count] of ["3", "2", "1", "1"].entries()) {
      const step = copy.demo.steps[index];
      const button = demo.getByRole("button", { name: `${index + 1} ${step.action}` });
      if (index > 0) await button.click();
      await expect(button).toHaveAttribute("aria-pressed", "true");
      await expect(demo.locator("[data-count]")).toHaveText(count);
      await checkNotificationIcon(page, icons[index]);
      await expect(demo.locator("[data-heading]")).toHaveText(step.heading);
      await expect(demo.locator("[data-message]")).toHaveText(step.message);
      await expect(demo.locator("[data-detail]")).toHaveText(step.detail);
    }
  });
}
