# Product page

Use the [Yamaha design guide](https://github.com/kzhrknt/awesome-design-md-jp/blob/main/design-md/yamaha/DESIGN.md) for the type, surfaces and controls. The header and favicon use the review bell. The menu bar in the demos shows the same bell in black, without the square, because that menu bar is always light.

The panel comes first. The grouping example shows how three repositories contribute to a single ticket. The notification demo walks through four moments on GitHub. The page ends with download and installation links. Below the md breakpoint, the hero's heading, introduction and download button are centered (user's decision, 2026-12-31). The download button is the hero's only action, and the download section has no link to other formats (user's decision, 2027-01-02).

## Link previews

When someone shares either product page on Slack or X, the preview should show the review bell beside the page title and description ([user's decision](https://github.com/yasuflatland-lf/pr-nudger/issues/312)).

Both pages use the app's square PNG for Open Graph and X summary cards (designer's call). Each page supplies its own title, description and absolute URL.

## Notification card

The demo card shows the app's notification icon for the event instead of the app icon (user's decision, 2026-12-30).

Step 1 uses the blue pull request mark for an incoming review request, following the [app's icon rule](../docs/ui/notifications.md#icon). The app sends no notification for the viewer's own actions. In the demo, submitting a review in step 2 uses the same blue pull request mark, and replying in step 3 uses the blue reply arrow (designer's call).

Step 4 shows the notification the app sends when the viewer's pull request becomes mergeable, with the pull request mark on green. The number next to the bell stays at 1 (user's decision, 2026-12-30). No explanatory text appears below the steps (user's decision, 2027-01-01).

The drawings in `public/notifications/` are copies of the SVGs in `src-tauri/icons/notifications/`. A Node test checks that the copies match byte for byte.

## Typography and color

Use the Hiragino Kaku Gothic Pro stack, normal letter spacing and 16px body text on a 28px line. Desktop headings use 32px and 28px at weight 700. Use #333 for text and #4b1e78 for primary actions and links. Reserve light lavender for matching group keys and, outside the grouping section, for hover and selected states.

The header’s GitHub link shows only the logo, with no outline, in a round 40px click target that turns light lavender on hover (user's decision).

## Grouping

The grouping section has two parts (user's decision, 2027-01-01). The band reaches both edges of the window (user's decision, 2026-12-31). It shows one ticket with three pull requests, each from a different repository. The white example card has 21px corners and the shadow `0 13px 34px #2312391a`. Lavender (#e3d0f0), blue (#d3d9f5) and pink (#f3dcea) glows fade into the hero's gray (#f6f6f6). The sizes and positions of the glows use powers of the golden ratio (user's decision, 2026-12-31). At 780px and below, the glows are wider and flatter so they don’t turn into vertical stripes (designer's call).

Below the band, the explanation uses `PhraseText`, which keeps Japanese phrases together and breaks lines after punctuation (user's decision, 2027-01-01). Three cards show the pattern, a matching PR title and the result in the panel. Lavender (#f0e2f7) marks the group key and blue (#dfe5fa) marks the sequence. In forced colors, the glows disappear. A solid outline marks the key and a dashed outline marks the sequence (designer's call). No text appears below the cards (user's decision, 2027-01-02).

Both parts are at most 1080px wide inside the page margins. At 780px and below, the example sits below the text and the two together take up at most 520px of width. The heading, body and note above the example are centered at these widths (user's decision, 2027-01-02). The example itself stays left aligned.

At 1144px and above, the section reaches its full 1080px width, so the pattern and the PR title each fit on one line even when fonts vary (designer's call).

The three cards sit side by side at these widths and follow a 1 : 1.272 : 1.272 width ratio. The factor 1.272 approximates the square root of the golden ratio and keeps the pattern on one line (user's decision, 2027-01-01). Each arrow takes up only its own width. The three cards stack at 1143px and below, with a maximum width of 520px and arrows pointing down.

## Spacing

The header spans the viewport (user's decision, 2026-12-31). Leave 16px on each side, 32px from 48rem and 48px from 65rem. The main content and footer keep their 1200px width limit.

Keep the 60px corner radius on all primary actions. In all four download buttons, the widest label sets a common distance from the button's left edge to the icon, and each label is left aligned after its icon (user's decision, 2026-12-31).

Successive Fibonacci intervals approximate the golden ratio. For grouping, the mobile column applies at 780px and below unless the row gives a different breakpoint.

| Space | Desktop | Mobile |
| --- | ---: | ---: |
| GitHub icon button diameter | 40px | 40px |
| Download label to icon | 13px | 13px |
| Download button side padding | 21px | 21px |
| Grouping section top and bottom | 89px | 55px |
| Grouping heading to introduction | 21px | 21px |
| Grouping introduction to band | 34px | 21px |
| Grouping band top and bottom padding | 55px | 34px |
| Repository heading to body | 21px | 21px |
| Repository body to note | 13px | 13px |
| Repository text to example | 55px above 1000px, 34px otherwise | 21px |
| Example padding | 34px above 1000px, 21px otherwise | 21px |
| Band to pattern heading | 55px | 34px |
| Pattern heading to explanation | 13px | 13px |
| Explanation to cards | 34px | 34px |
| Card to arrow | 21px above 1143px, 13px otherwise | 13px |
| Flow card padding | 21px | 21px |
| Flow card heading to content | 13px | 13px |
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

The Japanese page at `/` and the English page at `/en/` share a layout and use the catalogs in `src/locales/`. A link in the header switches between languages. The static grouping example and the interactive notification demo use fixed sample data.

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
SITE_PUBLISH=1 SITE_BASE=/pr-nudger/ SITE_RELEASE_FILE="$PWD/tests/fixtures/release.json" pnpm build
pnpm exec playwright install chromium
pnpm test:e2e
```
