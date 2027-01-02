---
type: UI Spec
title: Visual style
description: The spacing scale, type scale, proportions, and emphasis levels that every screen uses.
tags: [ui, design-tokens, spacing, typography]
generated: { by: "codex/gpt-6.3-astra", at: "2027-01-02T02:47:03Z" }
sources:
  - id: open-row-layout
    resource: Design session with the user (2027-01-02)
    title: User choice of the open row layout
  - id: tertiary-text
    resource: Design session with the user (2027-01-02)
    title: User decision on the emphasis of times and the row triangle
  - id: icon-stroke
    resource: Design session with the user (2027-01-02)
    title: User decision on the stroke of 11px row icons
  - id: open-row-highlight
    resource: Design session with the user (2027-01-01)
    title: User decision on the highlight of an open row
  - id: faded-rows
    resource: Design session with the user (2027-01-01)
    title: User decisions on faded rows and contrast in dark appearance
  - id: issue-511
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/511
    title: User decision on lighter font smoothing on macOS (2027-01-01)
  - id: group-heading
    resource: Design session with the user (2027-01-01)
    title: Progress pie and count tag on group headings
  - id: row-tags
    resource: Design session with the user (2027-01-01)
    title: User decisions on row tags and the short time
  - id: issue-495
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/495
    title: "[2/8] Add the row tag to the shared components"
  - id: issue-485
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/485
    title: User decision on dark appearance sliders and the contrast warning (2027-01-01)
  - id: issue-483
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/483
    title: User decisions on dark appearance and the two level scales (2027-01-01)
  - id: issue-482
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/482
    title: "[3/7] Add a slider row and a warning line to the shared components"
  - id: settings-contrast
    resource: Design session with the user (2027-01-01)
    title: User request for text contrast in the settings window
  - id: panel-first-look
    resource: Design session with the user (2027-01-01)
    title: User decisions on the panel's first look
  - id: macos-settings
    resource: Design session with the user (2027-01-01)
    title: User decision on the macOS look of the settings window
  - id: login-spacing
    resource: Design session with the user (2027-01-01)
    title: User decision on login screen spacing
  - id: hig-accessibility
    resource: https://developer.apple.com/design/human-interface-guidelines/accessibility
    title: Apple Human Interface Guidelines, Accessibility
  - id: issue-7
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/7
    title: Design tokens, Tailwind theme, and shadcn/ui parts
  - id: design-session
    resource: Design session with the user (2026-12-29)
    title: User decisions from the design session
---

Every screen takes its sizes from the scales on this page. The user asked for spacing built on the Fibonacci sequence and the golden ratio, for type sizes and spacing that follow the weight of the information, and for the finish of a native menu bar app.[^design-session] The user approved the exact values below. [Shared components](components.md) says how the values become tokens.

# Spacing

Padding, gaps, and corner radii use Fibonacci numbers of pixels and nothing in between.

| Value | Typical use |
|---|---|
| 1 | Hairlines and borders |
| 2 | Between actor lines and before a status line that follows them. Inside the tab control. |
| 3 | Between an icon and its label. |
| 5 | Between the triangle and the title. Padding of small controls. Inset of a row from the panel edge. |
| 8 | Padding above and below a row. Padding inside fields. Between items on one line. |
| 13 | Padding at the panel edge. Between panel sections. Between an avatar and text in a notification. |
| 21 | Padding inside a window. Padding at the edge of the login screen. |
| 34 | Large icons and avatars. Between sections of the login screen. |
| 55 | Padding around an empty state |
| 89 | Largest spacing step[^issue-7] |

A size that centers one element inside another, such as half the difference of two values on the scale, is allowed.

# Gaps in the panel

The more two things differ, the more separates them. Use no gap or a small Fibonacci gap within a row, padding and a hairline between closed, unselected rows, and a wider gap between sections.

| Boundary | Gap |
|---|---|
| Closed title and tag row | 3 |
| Tags on the same line | 5 |
| Open title and reference | 0. The reference button has 5 of padding on each side and 1 above and below.[^open-row-layout] |
| Reference and muted mark in an open row | 5[^open-row-layout] |
| Reference and first actor or status line | 8[^open-row-layout] |
| Consecutive actor lines, or last actor line and status line | 2 |
| Status icon slot and label in the details | 8. Center the icon in a slot 21 wide to align the label with a single actor's name.[^open-row-layout] |
| One row and the next | Rows touch. Each closed row has 8 of padding above and below. A hairline separates neighbors unless either row is selected or open. |
| One section and the next | 13 |

Section and group headings are at least 34 tall. The parts of a group heading are 5 apart.[^group-heading] A section heading stays at the top as the list scrolls. It has a hairline above it and the same background as the panel. The chevron comes first on both headings (designer's call).

# Login screen

The [login screen](onboarding.md) is a short form and uses wider gaps than the list. The user approved these values.[^login-spacing]

| Boundary | Gap |
|---|---|
| A choice and its note, or the token field and its failure text | 2 |
| A field and its label | 5 |
| The heading and the first choice | 8 |
| One choice and the next, or the token field and the link under it | 13 |
| The last choice or the link, and the button below it. The content and the panel edge. | 21 |
| The banner, the permission choice, and the token form | 34 |

The token field and the buttons that move the login forward are at least 34 tall, with 13px text and a corner radius of 8. Apple's default control size on macOS is 28 by 28 points. Apple also suggests about 12 points of padding around a control with a bezel and about 24 around one without.[^hig-accessibility] "Cancel" keeps the standard button size.[^login-spacing]

# Type

The base size is 13px. One step multiplies the size by the cube root of the golden ratio (about 1.174), so three steps multiply it by the golden ratio and 8, 13, and 21 all sit on the scale. The line height is the size times the golden ratio, rounded to a whole pixel.

| Size / line height | Used for |
|---|---|
| 11 / 18 | Group count tags, names in tags and actor lines,[^open-row-layout] sequence, reference, action labels, excerpts, times, status lines, shortcuts, the footer |
| 13 / 21 | Titles, section and group headings, section counts, menu items, typed text |
| 15 / 24 | Page titles in the settings window, the account name, the empty-state message |
| 18 / 29 | Not used in the first version |
| 21 / 34 | Not used in the first version |

The pixel values apply at the OS default text size and scale with the OS setting, as [Shared components](components.md) requires.

On macOS, text uses `antialiased` font smoothing in every window and both appearances.[^issue-511]

# Emphasis follows the weight of the information

The viewer opens the panel to learn who did what and whether a pull request can merge. An element is drawn larger, heavier, or brighter the more it says about that.

| Level | Elements | Size | Weight | Color |
|---|---|---|---|---|
| 1. Read first | Pull request title | 13 | Medium | Primary text |
| 1. Read first | Action labels and status labels in tags | 11 | Regular | Secondary text, with the icon in the action or status color[^row-tags] |
| 1. Read first | Status labels in the details[^open-row-layout] | 11 | Regular | Primary text |
| 2. Who and what blocks | Actor names in the details[^open-row-layout] | 11 | Medium | Primary text |
| 3. Context | Section headings | 13 | Bold | Primary text |
| 3. Context | Group headings | 13 | Semibold | Primary text |
| 3. Context | Section counts (plain text) | 13 | Medium | Secondary text |
| 3. Context | Group counts (tags)[^group-heading] | 11 | Regular | Secondary text |
| 3. Context | Names in tags, excerpts, check names, notes | 11 | Regular | Secondary text |
| 4. Lookup | Sequence, repository name in a reference, shortcuts, muted mark in a row | 11 | Regular | Secondary text |
| 4. Lookup | Owner, number, middle dot and "yours" in an open row[^open-row-layout] | 11 | Regular | Tertiary text |
| 4. Lookup | Times, and the triangle beside a title | 11 | Regular | Tertiary text[^tertiary-text] |

Only panel rows use tertiary text. It never appears on a search highlight or in the settings window. A closed row with a repeated title uses the same reference colors as an open row (designer's call). A row without a summary, such as the settings preview, uses secondary text throughout the reference (designer's call). A highlighted part of a reference uses secondary text, because tertiary text on the highlight falls under 4.5 to 1 (designer's call). The muted mark in a row stays in secondary text when the row opens (designer's call).

Both tabs use the same type and colors (designer's call).[^panel-first-look] A middle dot separates the pull request number from "yours".

# Faded rows

The user chose how a faded row looks in each appearance.[^faded-rows]

| Appearance | A faded row |
|---|---|
| Light | The title, tags, reference, time and triangle use `--text-faint`. The title has regular weight. Icons lose their color and use `--text-faint` too. |
| Dark | All row content is at 50% opacity. Icons keep their hue and the title keeps its weight. |

Selecting or opening a row restores its normal appearance while the viewer reads it (designer's call). The hairline and group indent line keep their usual colors.

The user accepted an exception to the 4.5 to 1 minimum for faded rows in dark appearance.[^faded-rows] At the default dark levels, contrast is about 3.9 to 1 for the title, 3.4 to 1 for tags and gray icons, and between 2.7 to 1 and 3.2 to 1 for colored icons. Times and the triangle use tertiary text[^tertiary-text] and reach about 2.6 to 1 at half opacity.

# Action and status colors

Color is never the only signal. Every action and status has an icon and a label. Only the icon uses the action or status color.[^row-tags] The details follow the same rule (designer's call).

| Meaning | Color | Decided by |
|---|---|---|
| Review requested | Blue for a direct request, secondary text for a team request | Designer |
| Changes requested | Yellow | User[^design-session] |
| Replied | Purple | Designer |
| Approved, and ready to merge | Green | Designer |
| Merged progress | Green | User[^group-heading] |
| Reviewed progress | Blue | User[^group-heading] |
| Checks failed, and conflicts | Red | Designer |
| Search matches | Amber at 34% in light mode and at the opacity set by the background level in dark mode[^issue-483] | Designer |

# Proportions

| Subject | Size | Ratio |
|---|---|---|
| Panel | 377 wide, up to 610 tall | 1 to the golden ratio |
| Settings window | 754 by 466, with a sidebar of 144. On macOS the height includes the top strip. | The golden ratio to 1 |
| Avatar | 21, and 34 on the account page | |
| Icon | 13, and 11 inside a badge. In a row, and in the muted mark on a section heading, an 11px icon has a stroke of about 1.25px.[^icon-stroke] | |
| Search button | 34 square with a 21 icon | Each size is the one before it times the golden ratio: 13, 21, 34 |
| Header row | 34 tall, with 13 above and 8 below | The search field opens inside it, so the list does not move |
| Settings top strip on macOS | 47 tall: 13 above a 34 title row. The window buttons start 13 from the left. | The window buttons share a center line with the page title |
| Settings sidebar item | 34 tall. The first one is under the top strip on macOS, and 13 below the title bar elsewhere. | Outside macOS it shares a center line with the page title |
| Settings title row | 34 tall, with 13 above | The search field opens inside it, so the list does not move |
| Settings row | 34 with one line of text, 55 with two | 1 to the golden ratio |
| Settings row with a text field | As tall as its content, with 8 above and below. The name and the field start at the top. | The field stays in place when a reason appears under it |
| Control inside a settings row | 24 tall at most, and 21 for a switch | A row keeps its height whatever control it holds |
| Settings slider | 144 wide with a hit area 21 tall. The track is 3 tall. The round thumb is 13 across and has the same shadow as the switch thumb.[^issue-482] | |
| Corner radius | 13 for the panel, windows and tags[^issue-495], 8 for rows and fields, 5 for small controls, 3 for slot chips in `PatternField` and search highlights in `MarkedText` | |
| Motion | 89ms and 144ms. None when the OS asks for reduced motion. | The row triangle turns in 89ms. Details appear and disappear immediately.[^panel-first-look] |

# Emphasis in the settings window

The settings window follows the same rule with its own levels. The body starts 13 under the title row. A note sits 2 under its section heading, the card 5 under that, and two sections are 21 apart.

| Level | Elements | Size | Weight | Color |
|---|---|---|---|---|
| 1. Where the viewer is | The page title | 15 | Semibold | Primary text |
| 2. Who is logged in | The account name | 15 | Semibold | Primary text |
| 3. What a section holds | Section headings | 13 | Semibold | Primary text |
| 4. What can be changed | Row names. Sidebar items. | 13 | Medium, and semibold for the selected sidebar item | Primary text. A muted repository's name is in secondary text. |
| 5. Explanation | The note under a section heading. The second line of a row. Labels on buttons and lists. | 11 | Regular, and medium for labels | Secondary text |

# Selection and surfaces

In the panel, the pointer and keyboard select a row, heading, reference, actor line, status line, or banner button the same way. The selection has a pale blue fill and a 1px blue inner ring.[^panel-first-look]

While the title or a detail of an open row is selected, a 1px blue inner ring surrounds the whole card and the rest of the card has a soft fill.[^open-row-highlight] A selected title has the blue fill without a ring of its own. A selected reference, actor line or status line has the blue fill and its own 1px blue inner ring. A selected closed row has the blue fill and a 1px blue inner ring with no separate card ring.

| Appearance | Fill | Ring |
|---|---|---|
| Light | `#dce6f6` | `#0b5fd9` |
| Dark | `selected` from the background level[^issue-483] | `#77adff` |

Settings text must reach a contrast ratio of at least 4.5:1 against its background in light appearance and at the default dark levels.[^settings-contrast][^issue-485] Other dark levels can give less contrast. [General settings](settings.md#general) warns the viewer when the [lowest contrast](#lowest-contrast) falls below 4.5:1.[^issue-485]

Like macOS settings screens, the settings window uses gray for selection. The current sidebar item, the selected pattern, and the result row or status line under the pointer have an opaque fill of `#dfdfe1` in light mode and `neutral-selected` in dark mode.[^issue-483] Row rings use the separator color. Cards are white in light mode. Outside select menus, the settings window reserves blue for switches, the filled part of a slider, primary buttons, links, and focus rings.[^macos-settings][^issue-482]

In both windows, text, icons, avatars, sequences, counts and search highlights keep their colors.[^panel-first-look][^macos-settings] The closed row summary uses tags with a hairline border and no fill.[^row-tags] Labels in the details have no border or fill (designer's call).

The highlighted option in a select menu uses the accent fill, white text and a 30% white inner ring. Primary buttons keep the accent fill.

Pressed default and ghost buttons look the same in both windows. They use black at 16% in light mode and the `pressed` fill in dark mode.[^issue-483] The default button keeps its border, and the ghost button uses the default button's text color. A pressed primary button has a 30% white inner ring.

The base layer paints no background, and each window root paints its own surface. The panel and login screen share an opaque background that follows the OS appearance. In light mode the background is `#f8f8fa` with black secondary text at 68% opacity and black tertiary text at 58%.[^tertiary-text]

# Dark appearance

The user chose a softer default and separate controls for the background and text. Each level is a whole number from 0 to 100. Both default to 50, which gives a `#333437` background and white primary text at 91% opacity.[^issue-483]

## Background level

The background level `b` sets a position on the scale below. For `b ≤ 50`, the position is `b / 50 * 51`. Above 50 it is `51 + (b - 50) / 50 * 105`. The default position is 51. Between adjacent positions, interpolate each RGB channel or opacity linearly.[^issue-483]

| Dark color | 0 | 30 | 72 | 156 | Dark meanings |
|---|---|---|---|---|---|
| `background` | `#000000` | `#1e1f22` | `#48494c` | `#9c9da0` | `--surface`, `--background` |
| `selected` | `#102748` | `#183560` | `#2c5089` | `#3a66ab` | `--selected` |
| `neutral-selected` | `#202124` | `#3b3c3f` | `#5c5d60` | `#b4b5b8` | `--neutral-selected` |
| `review-requested` | `#82b4ff` | `#82b4ff` | `#aaccff` | `#d9e8ff` | `--action-review-requested` |
| `changes-requested` | `#f5cd47` | `#f5cd47` | `#f5cd47` | `#ffeaa8` | `--action-changes-requested` |
| `replied` | `#b9a2ff` | `#b9a2ff` | `#d1c2ff` | `#ebe4ff` | `--action-replied` |
| `approved` | `#5ad487` | `#5ad487` | `#7edda1` | `#d0f5dd` | `--action-approved` |
| `blocked` | `#ff8078` | `#ff8078` | `#ffb8b3` | `#ffe3e1` | `--status-blocked` |
| `placeholder`, white at | 0.56 | 0.56 | 0.77 | 1 | `--text-faint` |
| `control-active`, white at | 0.17 | 0.17 | 0.10 | 0.10 | `--control-active` |
| `pressed`, white at | 0.22 | 0.22 | 0.12 | 0.12 | `--pressed`, `--settings-pressed` |
| `failure-fill`, `blocked` at | 0.12 | 0.12 | 0.06 | 0.06 | `--failure-fill` |
| `search-highlight`, `#f2c14e` at | 0.16 | 0.16 | 0.08 | 0.08 | `--search-highlight` |

## Text level

The text level `t` sets the opacity of white text. Calculate all opacities before rounding.[^issue-483]

| Dark color | Opacity | Dark meaning |
|---|---|---|
| `text-primary` | `0.46 + 0.45 * t / 50` through 50, then `0.91 + 0.09 * (t - 50) / 50` | `--foreground` |
| `text-secondary` | `0.88` times the unrounded primary opacity | `--text-secondary` |
| `text-tertiary` | `0.68` times the unrounded primary opacity[^tertiary-text] | `--text-tertiary` |

Round RGB channels to whole numbers and opacity to three decimal places. Write opaque colors as `#rrggbb` and translucent colors as `rgba(r, g, b, a)`.

## Lowest contrast

The lowest contrast calculation excludes [faded rows](#faded-rows).[^faded-rows] All other text, icons and progress pies in both windows must reach 4.5 to 1 at the default levels. The lowest ratio across the pairs below is 4.73 to 1. Start each stack on `background` and add layers from left to right. Both `hover` and `card` are white at 6%, `muted` is white at 8%, and `slot` is `review-requested` at 16%.[^issue-483]

| Text, icon or progress pie color | Layers above the background |
|---|---|
| `text-primary` and `text-secondary` | None, `hover`, `selected`, `card`, and `card + neutral-selected`. Check each with and without `search-highlight`. Also check `muted` alone. |
| `text-tertiary` | None, `hover`, and `selected` |
| `text-primary` only | `hover + muted`, `selected + muted`, `hover + neutral-selected`, `card + muted`, `muted + slot`, `card + muted + slot`, and `muted + control-active` |
| `text-primary` on buttons | Add `muted` or `pressed` to each of the following bases. Use no layer, `card`, `failure-fill`, `hover`, and `card + neutral-selected`. Also check `control-active` on the first three bases. |
| `placeholder` | `muted` |
| All four action colors and `blocked` | None, `hover`, and `selected` |
| `blocked` | Also `failure-fill` and `card` |
| `approved` | Also `card` |

# Reference mock

Use the [reference mock](assets/prototype.html) for notifications.[^design-session] It predates the current panel and settings window and has no login screen. Use this document for their sizes and colors.[^panel-first-look][^macos-settings]

Only its look is reused. Its script holds throwaway copies of rules that belong to the domain layer, and its text table is the starting point for the message catalogs in [Languages](languages.md). Where the mock and a document disagree, the document is right.

# What the scales do not cover

The OS draws the tray icon, the tray menu, notifications, and window title bars. Their sizes are the OS's own. The settings window on macOS has no visible title bar. The OS draws only its window buttons, and the sidebar reaches the top of the window.[^macos-settings]

[^group-heading]: Design session with the user (2027-01-01)
[^issue-485]: User decision on dark appearance sliders and the contrast warning, issue #485, 2027-01-01
[^issue-483]: User decisions on dark appearance and the two level scales, issue #483, 2027-01-01
[^settings-contrast]: User request for text contrast in the settings window
[^panel-first-look]: User decisions on the panel's first look
[^design-session]: User decisions from the design session
[^issue-7]: Design tokens, Tailwind theme, and shadcn/ui parts
[^macos-settings]: User decision on the macOS look of the settings window
[^login-spacing]: User decision on login screen spacing
[^hig-accessibility]: Apple Human Interface Guidelines, Accessibility
[^issue-482]: Add a slider row and a warning line to the shared components, issue #482
[^issue-495]: Row tag sizes, issue #495
[^row-tags]: Design session with the user (2027-01-01)
[^issue-511]: User decision on lighter font smoothing on macOS, issue #511, 2027-01-01
[^faded-rows]: Design session with the user (2027-01-01)
[^open-row-highlight]: Design session with the user (2027-01-01)
[^tertiary-text]: Design session with the user (2027-01-02)
[^open-row-layout]: Design session with the user (2027-01-02)
[^icon-stroke]: Design session with the user (2027-01-02)
