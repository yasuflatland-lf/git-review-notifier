---
type: UI Spec
title: Visual style
description: The spacing scale, type scale, proportions, and emphasis levels that every screen uses.
tags: [ui, design-tokens, spacing, typography]
generated: { by: "codex/gpt-6.3-astra", at: "2027-01-01T00:50:50Z" }
sources:
  - id: panel-first-look
    resource: Design session with the user (2027-01-01)
    title: User decisions on the panel's first look
  - id: login-spacing
    resource: Design session with the user (2027-01-01)
    title: User decision on login screen spacing
  - id: hig-accessibility
    resource: https://developer.apple.com/design/human-interface-guidelines/accessibility
    title: Apple Human Interface Guidelines, Accessibility
  - id: issue-7
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/7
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
| 2 | Between details in an open row. Inside the tab control. |
| 3 | Between an icon and its label. |
| 5 | Between the triangle and the title. Padding of small controls. Inset of a row from the panel edge. |
| 8 | Padding above and below the title and summary as a pair. Padding inside fields. Between items on one line. |
| 13 | Padding at the panel edge. Between panel sections. Between an avatar and text in a notification. |
| 21 | Padding inside a window. Padding at the edge of the login screen. |
| 34 | Large icons and avatars. Between sections of the login screen. |
| 55 | Padding around an empty state |
| 89 | Largest spacing step[^issue-7] |

A size that centers one element inside another, such as half the difference of two values on the scale, is allowed.

# Gaps follow the boundary

The more two things differ, the more separates them. Use no gap or a small Fibonacci gap within a row, padding and a hairline between closed, unselected rows, and a wider gap between sections.

| Boundary | Gap |
|---|---|
| Title and summary | No gap |
| Consecutive details in an open row | 2 |
| One row and the next | Rows touch. Each closed row has 8 of padding above and below. A hairline separates neighbors unless either row is selected or open. |
| One section and the next | 13 |

Section and group headings are at least 34 tall. A section heading stays at the top as the list scrolls. It has a hairline above it and the same background as the panel. The chevron comes first on both headings (designer's call).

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
| 11 / 18 | Sequence, reference, action labels, excerpts, times, status lines, shortcuts, the footer |
| 13 / 21 | Titles, actor names, section and group headings, counts, menu items, typed text |
| 15 / 24 | The account name, the empty-state message |
| 18 / 29 | Page titles in the settings window |
| 21 / 34 | Not used in the first version |

The pixel values apply at the OS default text size and scale with the OS setting, as [Shared components](components.md) requires.

# Emphasis follows the weight of the information

The viewer opens the panel to learn who did what and whether a pull request can merge. An element is drawn larger, heavier, or brighter the more it says about that.

| Level | Elements | Size | Weight | Color |
|---|---|---|---|---|
| 1. Read first | Pull request title | 13 | Medium | Primary text |
| 1. Read first | "Changes requested", "Replied", "Approved", "Ready to merge" | 11 | Semibold | Action or status color |
| 2. Who and what blocks | Actor names | 13 | Medium | Primary text |
| 2. Who and what blocks | Merge blockers | 11 | Semibold | Status color |
| 3. Context | Section headings | 13 | Bold | Primary text |
| 3. Context | Group headings | 13 | Semibold | Primary text |
| 3. Context | Heading counts | 13 | Medium | Secondary text |
| 3. Context | Excerpts, check names, notes | 11 | Regular | Secondary text |
| 4. Lookup | Sequence, reference, "yours", times, shortcuts, reasons for waiting | 11 | Regular | Secondary text |
| 4. Lookup | "Review requested" | 11 | Semibold | Blue for a direct request, secondary text for a team request |

Both tabs use the same type and colors (designer's call).[^panel-first-look] A middle dot separates the pull request number from "yours".

# Action and status colors

Color is never the only signal. Every action and status has an icon and a label. The color applies to both.

| Meaning | Color | Decided by |
|---|---|---|
| Review requested | Blue for a direct request, secondary text for a team request | Designer |
| Changes requested | Yellow | User[^design-session] |
| Replied | Purple | Designer |
| Approved, and ready to merge | Green | Designer |
| Checks failed, and conflicts | Red | Designer |
| Search matches | Amber at 34% in light mode and 22% in dark mode | Designer |

# Proportions

| Subject | Size | Ratio |
|---|---|---|
| Panel | 377 wide, up to 610 tall | 1 to the golden ratio |
| Settings window | 754 by 466, with a sidebar of 144 | The golden ratio to 1 |
| Avatar | 21, and 34 on the account page | |
| Icon | 13, and 11 inside a badge | |
| Search button | 34 square with a 21 icon | Each size is the one before it times the golden ratio: 13, 21, 34 |
| Header row | 34 tall, with 13 above and 8 below | The search field opens inside it, so the list does not move |
| Settings sidebar item | 34 tall, the first one 13 below the title bar | It shares a center line with the page title |
| Settings title row | 34 tall, with 13 above | The search field opens inside it, so the list does not move |
| Settings row | 34 with one line of text, 55 with two | 1 to the golden ratio |
| Control inside a settings row | 24 tall at most, and 21 for a switch | A row keeps its height whatever control it holds |
| Corner radius | 13 for the panel and windows, 8 for rows and fields, 5 for small controls, 3 for tags | |
| Motion | 89ms and 144ms. None when the OS asks for reduced motion. | The row triangle turns in 89ms. Details appear and disappear immediately.[^panel-first-look] |

# Emphasis in the settings window

The settings window follows the same rule with its own levels. The page description sits 2 under the title row, the body starts 13 under that, and two cards are 21 apart.

| Level | Elements | Size | Weight | Color |
|---|---|---|---|---|
| 1. Where the viewer is | The page title | 18 | Semibold | Primary text |
| 2. Who is logged in | The account name | 15 | Semibold | Primary text |
| 3. What can be changed | Row names. Sidebar items. | 13 | Medium, and semibold for the selected sidebar item | Primary text. A muted repository's name is in secondary text. |
| 4. Explanation | The page description. The second line of a row. Labels on buttons and lists. | 11 | Regular, and medium for labels | Secondary text |

The window title is 13px semibold in secondary text. It is quieter than the page title because the sidebar already shows where the viewer is.

# Selection and surfaces

The pointer and keyboard select a row, heading, reference, actor line, status line, or banner button the same way. The selection has a pale blue fill and a 1px inner ring. Text and icons keep their colors.[^panel-first-look] When a reference, actor line or status line is selected, the rest of its row has a soft fill.

| Appearance | Fill | Ring |
|---|---|---|
| Light | `#dce6f6` | `#0b5fd9` |
| Dark | `#183560` | `#77adff` |

Active items in settings select menus use the accent fill, white text, and a 30% white inner ring.

Pressed default and ghost buttons use a 16% black fill in light appearance and a 30% white fill in dark appearance (designer's call). The default button keeps its border, and the ghost button uses the default button's text color. A pressed primary button has a 30% white inner ring.

The base layer paints no background, and each window root paints its own surface. The panel and login screen share an opaque background that follows the OS appearance. It is `#f8f8fa` in light mode and `#1e1f22` in dark mode. Secondary text uses black at 68% opacity in light mode and white at 72% in dark mode.

# Reference mock

The mock the user approved is kept as [prototype.html](assets/prototype.html), one file that opens in a browser.[^design-session] It shows the panel, the settings window, the login screens, and the notifications in light and dark appearance. For panel colors, see [Action and status colors](#action-and-status-colors) and [Selection and surfaces](#selection-and-surfaces).

Only its look is reused. Its script holds throwaway copies of rules that belong to the domain layer, and its text table is the starting point for the message catalogs in [Languages](languages.md). Where the mock and a document disagree, the document is right.

# What the scales do not cover

The OS draws the tray icon, the tray menu, notifications, and window title bars. Their sizes are the OS's own.

[^panel-first-look]: User decisions on the panel's first look
[^design-session]: User decisions from the design session
[^issue-7]: Design tokens, Tailwind theme, and shadcn/ui parts
[^login-spacing]: User decision on login screen spacing
[^hig-accessibility]: Apple Human Interface Guidelines, Accessibility
