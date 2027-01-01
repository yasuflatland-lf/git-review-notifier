---
type: UI Spec
title: Visual style
description: The spacing scale, type scale, proportions, and emphasis levels that every screen uses.
tags: [ui, design-tokens, spacing, typography]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-31T23:10:00Z" }
sources:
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
| 2 | Between lines that belong together. Inside the tab control. |
| 3 | Between an icon and its label. Inside a badge. |
| 5 | Between blocks inside a row. Padding of small controls. Inset of a row from the panel edge. |
| 8 | Padding inside rows and fields. Between items on one line. |
| 13 | Padding at the panel edge. Between an avatar and text in a notification. |
| 21 | Padding inside a window. Between sections. Padding at the edge of the login screen. |
| 34 | Large icons and avatars. Between sections of the login screen. |
| 55 | Padding around an empty state |
| 89 | Largest spacing step[^issue-7] |

A size that centers one element inside another, such as half the difference of two values on the scale, is allowed.

# Gaps follow the boundary

The more two things differ, the wider the gap between them. Each boundary uses a larger Fibonacci number than the one inside it.

| Boundary | Gap |
|---|---|
| Two lines that belong together, such as two actor lines | 2 |
| Blocks inside a row: title with reference, actor lines, status line | 5 |
| One row and the next | 13 |
| One section and the next | 21 |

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
| 11 / 18 | Reference, time, excerpt, badges, section headings, shortcuts, the footer |
| 13 / 21 | Titles, actor names, group keys, "Ready to merge", menu items, typed text |
| 15 / 24 | Page titles in the settings window, the account name, the empty-state message |
| 18 / 29 | Not used in the first version |
| 21 / 34 | Not used in the first version |

The pixel values apply at the OS default text size and scale with the OS setting, as [Shared components](components.md) requires.

# Emphasis follows the weight of the information

The viewer opens the panel to learn who did what and whether a pull request can merge. An element is drawn larger, heavier, or brighter the more it says about that.

| Level | Elements | Size | Weight | Color |
|---|---|---|---|---|
| 1. Read first | The title of each pull request. The "Changes requested", "Replied", and "Approved" badges. "Ready to merge". | 13, badges 11 | Semibold | Primary text, or the action or status color |
| 2. Who and what blocks | Actor names. "Checks failed" and "Conflicts". | 13, status 11 | Medium, status semibold | Primary text, or the status color |
| 3. Context | Excerpts. Section headings. Group counts. The detail after "Checks failed". | 11 | Regular, headings semibold | Secondary text |
| 4. Lookup | Repository and number, "yours", times, shortcuts, "Review requested", "Waiting". | 11 | Regular | Faint text |

These rules follow from the table.

- Rows in both tabs use the same type and colors (designer's call).
- "Review requested" is plain colored text with no pill. Every row in "Review" carries it, and a pill on each would outweigh the titles. The other three badges keep their pill.
- "Ready to merge" is 13px semibold on a tinted bar. "Checks failed" and "Conflicts" are 11px semibold on a tinted bar. "Waiting" is 11px regular with no bar.
- The reference line is faint and "yours" is plain text after a middle dot.

# Action and status colors

Each action and each merge state has one color, used for its badge or status line everywhere.

| Meaning | Color | Decided by |
|---|---|---|
| Review requested | Blue | Designer |
| Changes requested | Yellow | User[^design-session] |
| Replied | Purple | Designer. It moved off yellow when the user gave yellow to "Changes requested". |
| Approved, and ready to merge | Green | Designer |
| Checks failed, and conflicts | Red | Designer |
| Search matches | A yellow tint behind the text | Designer |

The exact values are tokens in the Tailwind theme, one set for light appearance and one for dark. Color is never the only signal: every badge has an icon and a label.

Inside a selected row in the panel the badges turn white on the accent fill, with one exception: "Changes requested" keeps its yellow fill with dark text, so it stays the first thing read.[^design-session]

# Proportions

| Subject | Size | Ratio |
|---|---|---|
| Panel | 377 wide, up to 610 tall | 1 to the golden ratio |
| Settings window | 754 by 466, with a sidebar of 144. On macOS the height includes the top strip. | The golden ratio to 1 |
| Avatar | 21, and 34 on the account page | |
| Icon | 13, and 11 inside a badge | |
| Search button | 34 square with a 21 icon | Each size is the one before it times the golden ratio: 13, 21, 34 |
| Header row | 34 tall, with 13 above and 8 below | The search field opens inside it, so the list does not move |
| Settings top strip on macOS | 47 tall: 13 above a 34 title row. The window buttons start 13 from the left. | The window buttons share a center line with the page title |
| Settings sidebar item | 34 tall. The first one is under the top strip on macOS, and 13 below the title bar elsewhere. | Outside macOS it shares a center line with the page title |
| Settings title row | 34 tall, with 13 above | The search field opens inside it, so the list does not move |
| Settings row | 34 with one line of text, 55 with two | 1 to the golden ratio |
| Settings row with a text field | As tall as its content, with 8 above and below. The name and the field start at the top. | The field stays in place when a reason appears under it |
| Control inside a settings row | 24 tall at most, and 21 for a switch | A row keeps its height whatever control it holds |
| Corner radius | 13 for the panel and windows, 8 for rows and fields, 5 for small controls, 3 for tags | |
| Motion | 89ms and 144ms. None when the OS asks for reduced motion. | |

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

Outside the settings window, a selected element is filled with the accent color, has a 1px inner ring, and draws its text in white. The pointer moves the selection as it does in a native menu, so hovering and keyboard selection look the same. When an actor line or a status line inside a row is selected, the line takes the accent fill and its row takes a faint fill.

The settings window selects in gray, as macOS settings screens do.[^macos-settings] The current sidebar item, the selected pattern, and the row under the pointer in the result area take an opaque gray fill, and their text and badges keep their normal colors. A status line under the pointer takes the same gray fill and keeps the color of its state. The highlighted option in an open list keeps the accent fill and white text, as in a macOS menu (designer's call). Blue is otherwise left to switches, primary buttons, links, and focus rings. Cards in this window are white in light appearance.

Pressed default and ghost buttons use a 16% black fill in light appearance and a 30% white fill in dark appearance (designer's call). The default button keeps its border, and the ghost button uses the default button's text color. A pressed primary button has a 30% white inner ring.

The base layer paints no background, and each window root paints its own surface. The panel surface is translucent with the background blurred where the OS supports it, and solid elsewhere. Light and dark appearance follow the OS.

# Reference mock

The mock the user approved is kept as [prototype.html](assets/prototype.html), one file that opens in a browser.[^design-session] It shows the panel, the settings window, the login screens, and the notifications in light and dark appearance. Take the color values and the motion timings from it.

The settings window no longer follows the mock.[^macos-settings] This document and [Settings](settings.md) define its look.

Only its look is reused. Its script holds throwaway copies of rules that belong to the domain layer, and its text table is the starting point for the message catalogs in [Languages](languages.md). Where the mock and a document disagree, the document is right.

# What the scales do not cover

The OS draws the tray icon, the tray menu, notifications, and window title bars. Their sizes are the OS's own. The settings window on macOS has no visible title bar. The OS draws only its window buttons, and the sidebar reaches the top of the window.[^macos-settings]

[^design-session]: User decisions from the design session
[^issue-7]: Design tokens, Tailwind theme, and shadcn/ui parts
[^macos-settings]: User decision on the macOS look of the settings window
[^login-spacing]: User decision on login screen spacing
[^hig-accessibility]: Apple Human Interface Guidelines, Accessibility
