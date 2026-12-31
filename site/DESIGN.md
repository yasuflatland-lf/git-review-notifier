# Product page

Use the [Yamaha design guide](https://github.com/kzhrknt/awesome-design-md-jp/blob/main/design-md/yamaha/DESIGN.md) for the type, surfaces and controls. The header and favicon use the review bell. The menu bar in the demos shows the same bell in black, without the square, because that menu bar is always light.

The panel comes first. The grouping example shows how three repositories contribute to a single ticket. The notification demo walks through four moments on GitHub. The page ends with download and installation links. Below the md breakpoint, the hero's heading, introduction and two actions are centered (user's decision, 2026-12-31).

## Link previews

When someone shares either product page on Slack or X, the preview should show the review bell beside the page title and description ([user's decision](https://github.com/yasuflatland-lf/git-review-notifier/issues/312)).

Both pages use the app's square PNG for Open Graph and X summary cards (designer's call). Each page supplies its own title, description and absolute URL.

## Notification card

The demo card shows the app's notification icon for the event instead of the app icon (user's decision, 2026-12-30).

Step 1 uses the blue pull request mark for an incoming review request, following the [app's icon rule](../docs/ui/notifications.md#icon). The app sends no notification for the viewer's own actions. In the demo, submitting a review in step 2 uses the same blue pull request mark, and replying in step 3 uses the blue reply arrow (designer's call).

Step 4 shows the notification the app sends when the viewer's pull request becomes mergeable, with the pull request mark on green. The number next to the bell stays at 1. The text below the demo explains that the number disappears when the viewer merges the pull request on GitHub (user's decision, 2026-12-30).

The drawings in `public/notifications/` are copies of the SVGs in `src-tauri/icons/notifications/`. A Node test checks that the copies match byte for byte.

## Typography and color

Use the Hiragino Kaku Gothic Pro stack, normal letter spacing and 16px body text on a 28px line. Desktop headings use 32px and 28px at weight 700. Use #333 for text and #4b1e78 for primary actions and links. Reserve light lavender for matching group keys and, outside the grouping section, for hover and selected states.

The header’s GitHub link shows only the logo, with no outline, in a round 40px click target that turns light lavender on hover (user's decision).

## Grouping surfaces

The explanations and the example sit on a band that reaches both edges of the window (user's decision, 2026-12-31). Lavender (#e3d0f0), blue (#d3d9f5) and pink (#f3dcea) glows fade into the hero's gray (`--color-surface`, #f6f6f6). Their sizes and positions use powers of the golden ratio (user's decision, 2026-12-31). At 780px and below the band is tall, so the glows are wider and flatter to keep them from turning into vertical stripes (designer's call).

The example and the selected topic are opaque white cards (user's decision, 2026-12-31) with the shadow `0 13px 34px #2312391a`. The example has 21px corners and the topics have 13px corners. A hovered topic turns half-transparent white, and key chips stay lavender in every state (designer's call).

Use #222 for topic headings and body text, #41156a for the pattern heading and unselected numbers, and `rgb(75 30 120 / 17%)` for dividers, which stay visible on the lavender glow (designer's call).

In forced colors, the glows disappear and a dashed outline marks the selected topic. While that topic has keyboard focus, the solid focus outline replaces the dashed outline.

## Spacing

The header spans the viewport (user's decision, 2026-12-31). Leave 16px on each side, 32px from 48rem and 48px from 65rem. The main content and footer keep their 1200px width limit.

Keep the 60px corner radius on all primary actions. In all four download buttons, the widest label sets a common distance from the button's left edge to the icon, and each label is left aligned after its icon (user's decision, 2026-12-31). Separate the three grouping topics with two 1px rules. Leave equal space above and below each rule. Successive Fibonacci intervals approximate the golden ratio.

| Space | Desktop | Mobile |
| --- | ---: | ---: |
| GitHub icon button diameter | 40px | 40px |
| Download label to icon | 13px | 13px |
| Download button side padding | 21px | 21px |
| Grouping section top and bottom | 89px | 55px |
| Grouping introduction to band | 34px | 21px |
| Grouping band top and bottom padding | 55px | 34px |
| Grouping topic and example padding | 34px above 1000px, 21px otherwise | 21px |
| Gap between grouping columns | 55px above 1000px, 34px otherwise | 34px |
| Grouping divider to highlight edge | 13px | 13px |
| Grouping number to subheading | 13px | 13px |
| Grouping subheading to body | 13px | 13px |
| Grouping body to pattern examples | 34px | 21px |
| Download section heading to body | 21px | 13px |
| Body to download link | 34px | 21px |
| Download link to note | 21px | 13px |
| Download section top and bottom | 89px | 55px |

## 404 page

GitHub Pages returns the same `404.html` for every missing address, in either language. The page is in English only. Its copy is in `src/locales/not-found.json`, because the Japanese and English catalogs must have the same keys.

A panel sits in the middle of the wallpaper and holds the review bell, a `404` badge, the heading, one sentence and three link rows. The rows lead to the English product page, its downloads and the GitHub repository. The header shows only the logo and the GitHub icon. On a tall window the wallpaper stretches and the footer stays at the bottom.

| Space | Desktop | Mobile |
| --- | ---: | ---: |
| Panel maximum width | 456px | 456px |
| Minimum panel to window sides | 16px | 16px |
| Minimum panel to header and footer | 55px | 34px |
| Panel top and side padding | 34px | 21px |
| Panel bottom padding | 21px | 13px |
| Bell to heading | 13px | 13px |
| Heading to body | 13px | 13px |
| Body to link rows | 21px | 21px |
| Link row padding | 13px | 13px |

The heading is 28px on desktop and 22px on mobile. The bell is 55px. A row turns light lavender on hover.

## Behavior

The Japanese page at `/` and the English page at `/en/` share a layout and use the catalogs in `src/locales/`. A link in the header switches between languages. Both interactive examples use fixed sample data.

The hero download button jumps to the installer choices. Both languages use the same GitHub release JSON file. Set `SITE_RELEASE_FILE` to an absolute path. The normalized path must lie under `site/`, the OS temporary directory or `RUNNER_TEMP` (if set) both before and after following symlinks. An allowed directory is ignored if its value is empty or relative, or if the directory does not exist (designer's call). The resolved path must end in `.json` (designer's call). The fetch script applies the same rule when it writes the file. It resolves the parent directory for a new file and rejects dangling symlinks (designer's call).

The build validates the release and writes the four installer URLs into the HTML. A relative path, an unreadable file or an invalid release stops the build.

With no file, local builds link all four installers to the latest GitHub release page. `SITE_PUBLISH=1` requires a file. Keep release JSON and credentials out of `public/` and `dist/`.

## Local preview

```sh
cd site/
pnpm install --frozen-lockfile
pnpm dev
```

## Checks

Run these commands in `site/`. Playwright starts Astro preview on port 4306, tests the product pages and the 404 page of the fixture build in headless Chromium and stops the server.

```sh
pnpm check
pnpm typecheck
pnpm test
SITE_PUBLISH=1 SITE_BASE=/git-review-notifier/ SITE_RELEASE_FILE="$PWD/tests/fixtures/release.json" pnpm build
pnpm exec playwright install chromium
pnpm test:e2e
```
