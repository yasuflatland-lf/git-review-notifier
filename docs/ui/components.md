---
type: UI Spec
title: Shared components
description: The parts the screens are built from, design tokens, and accessibility criteria.
tags: [ui, components, design-tokens, accessibility]
generated: { by: "codex/gpt-6.3-astra", at: "2027-01-02T03:11:59Z" }
sources:
  - id: open-row-layout
    resource: Design session with the user (2027-01-02)
    title: User choice of the open row layout
  - id: icon-stroke
    resource: Design session with the user (2027-01-02)
    title: User decision on the stroke of 11px row icons
  - id: tertiary-text
    resource: Design session with the user (2027-01-02)
    title: User decision on the emphasis of times and the row triangle
  - id: issue-550
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/550
    title: "[1/6] Pass the reference to the screen in parts"
  - id: open-row-highlight
    resource: Design session with the user (2027-01-01)
    title: User decision on the highlight of an open row
  - id: issue-523
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/523
    title: "[6/6] Add the fading setting to General settings"
  - id: issue-522
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/522
    title: "[5/6] Fade old rows in the panel"
  - id: faded-rows
    resource: Design session with the user (2027-01-01)
    title: User decisions on faded rows and contrast in dark appearance
  - id: number-toggle
    resource: Design session with the user (2027-01-01)
    title: User decision to pair a typed number with a switch
  - id: issue-520
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/520
    title: "[3/6] Add a number field with a switch to the shared components"
  - id: updating-text
    resource: Design session with the user (2027-01-01)
    title: User decision on the updating text in the footer
  - id: group-heading
    resource: Design session with the user (2027-01-01)
    title: Progress pie and count tag on group headings
  - id: row-tags
    resource: Design session with the user (2027-01-01)
    title: User decisions on row tags and the short time
  - id: issue-494
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/494
    title: "[1/8] Add the short time format for rows"
  - id: issue-495
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/495
    title: "[2/8] Add the row tag to the shared components"
  - id: issue-497
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/497
    title: "[4/8] Add the progress pie to the shared components"
  - id: issue-485
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/485
    title: User decision on dark appearance sliders and the contrast warning (2027-01-01)
  - id: issue-482
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/482
    title: "[3/7] Add a slider row and a warning line to the shared components"
  - id: panel-first-look
    resource: Design session with the user (2027-01-01)
    title: User decisions on the panel's first look
  - id: macos-settings
    resource: Design session with the user (2027-01-01)
    title: User decision on the macOS look of the settings window
  - id: row-summary
    resource: Design session with the user (2027-01-01)
    title: Pull request summaries and details
  - id: issue-400
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/400
    title: "[29/50] Show command failures in the settings window through one helper"
  - id: issue-387
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/387
    title: "[16/50] Use one `Avatar` and one failure text component"
  - id: issue-337
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/337
    title: Show the update banner in the panel
  - id: issue-175
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/175
    title: "Settings: say when log out fails"
  - id: issue-7
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/7
    title: Design tokens, Tailwind theme, and shadcn/ui parts
  - id: issue-27
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/27
    title: Shared controls
  - id: issue-131
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/131
    title: Shared settings row, card, and caption
  - id: issue-133
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/133
    title: One collapsible heading and selection read from the ancestor
  - id: design-session
    resource: Design session with the user (2026-12-29)
    title: User decisions from the design session
---

The screens are assembled from a small set of shared components. The same look and behavior is never implemented in two places. The user asked for components to be shared.[^design-session] Component names follow the terms in the [Glossary](../product/glossary.md) and the type names in [Value objects](../domain/value-objects.md).

# Components

| Component | Role | Receives | Used in |
|---|---|---|---|
| `SectionList` | Draws a tree of sections, groups, and rows | The display tree and the current time (designer's call) | Both views of the [Panel](panel.md) |
| `CollapsibleHeading` | A button with a leading chevron that expands or collapses the content below it[^issue-133] | Variant (section or group), label, optional plain count, optional content before the label (`beforeLabel`) and on either side of the count, collapsed and selected states | `SectionHeader` and `GroupHeader` |
| `SectionHeader` | A section heading with a name, a count, and collapse | Name, count, collapsed or not | Category headings and repository headings |
| `GroupHeader` | A group key with an optional progress pie before it, an optional count tag after it and the shared repository at the right[^group-heading] | `GroupKey`, optional `SeriesProgress` and count, repository name when shared, collapsed and selected states | The panel and the Grouping preview in settings, which omits the pie and tag |
| `ProgressPie` | A pie showing the share of a series that is done[^issue-497] | Kind (merged or reviewed), number done, total and an optional ID | Inside `GroupHeader` in the panel |
| `PullRequestRow` | A title with an optional sequence. Panel rows add a triangle, a short time at the right and a summary below the title when closed.[^row-tags][^open-row-layout] The new-activity dot comes before the time (designer's call). A flagged reference wraps below the closed summary. An open row puts the reference button directly under the title, with the muted mark beside it when present. Actor lines and any status line follow 8px below.[^open-row-layout] | Row data, current time, open state, optional `faded` flag (defaults to false), selection and handlers | The panel and the result area in settings |
| `RowReference` | The owner and repository name when present, then the number. A middle dot and "yours" follow when the viewer is the author.[^issue-550] | `ReferenceText`, `ViewerAuthored` and `tone` (`secondary` or `tertiary`) | Inside `PullRequestRow` |
| `RowSummary` | A closed row shows the optional blocker, the action or status and any people as tags on one line, then the muted mark when present.[^row-tags] An open row hides the tags and leaves both the blocker tag and the muted mark out of `RowSummary`.[^open-row-layout] | Row data, open state and the ID for the accessible name | Inside `PullRequestRow` |
| `ActorActionLine` | An avatar and an 11px medium name in primary text, followed by the action badge, excerpt and time[^open-row-layout] | `Actor`, `Action`, count, excerpt, time | Inside `PullRequestRow` |
| `RowTime` | The short time of a row or an actor line[^issue-494] | The time, current time and optional ID | Inside `PullRequestRow` and `ActorActionLine` |
| `ActionBadge` | A colored action icon and a regular label in secondary text. The 11px icon has a stroke of about 1.25px.[^icon-stroke] | An actor line or summary signal with the action kind, review request target or reply count | Inside `ActorActionLine` and `RowSummary` |
| `BlockerMark` | A red `CircleX` alone in the first tag of a closed row with unanswered activity and blockers.[^row-tags] It keeps the summary icon size and never shrinks (designer's call). | Blockers and the ID for the accessible name | Inside `RowSummary` |
| `StatusLine` | The [status line](panel.md#status-line) with merge readiness or blockers before approval. In the details, the icon sits in the center of a 21px slot, 8px from the label. `StatusLabel` uses primary text in the details and draws the short status in secondary text in the summary tag. Check names and notes use secondary text.[^open-row-layout] | Status data, selection and handlers | Inside `PullRequestRow` |
| `Tag` | A bordered pill that frames one fact about a row or group.[^issue-495] In a row, the 11px icon has a stroke of about 1.25px.[^icon-stroke] | Content, optional `iconOnly`, `shrink`, ID and class name | Inside `RowSummary` and `GroupHeader` in the panel |
| `SequenceTag` | The sequence in secondary text with tabular digits | `Sequence` and an optional ID | Inside `PullRequestRow` |
| `NewDot` | The new-activity dot | An optional ID | Inside `PullRequestRow` and on the "Watching" tab |
| `Button` | Wraps the shadcn/ui Button and is the only button screens may import | Label or icon, variant, size, click handler | The panel and settings |
| `NumberField` | A text field for a whole number[^issue-520] | Value, minimum, maximum, commit handler, disabled state, label IDs and optional description ID | `NumberToggleRow` |
| `PasswordField` | A labeled field that masks typed text | Label, value, read-only state, change handler | Token login |
| `ProgressMark` | A spinner with an accessible name | Label | Device login and `PanelFooter` |
| `SearchField` | The search button, and the field it opens into with a match count and a close button | Query text, match count, open or closed | The panel and the muted repositories page |
| `SegmentedControl` | The panel tabs | Selected value and options, each with a label and an optional count or dot | The panel |
| `Banner` | A message with an optional button | Kind, text, button | Notice for available updates in the panel[^issue-337], failure in the panel and on the [login screen](onboarding.md) |
| `ErrorBoundary` | Shows a failure banner with "Reload" in place of a screen that failed while drawing | The screen | Around the panel and the settings window |
| `UndoToast` | Offers "Undo" for a fixed time | Text, undo handler | Settings |
| `PanelFooter` | Update time, or "Updating..." during a sync, then Refresh and Settings with their shortcuts | Time of last update, sync progress, locale on failure and shortcuts | The panel |
| `EmptyState` | What is shown when a list is empty | Text, optional detail, icon and button | The panel and each list in settings |
| `PatternField` | An input field that shows slots as chips | Label, pattern text, validation result, change and confirm handlers | Settings |
| `PatternPreview` | The preview result | The result | Settings |
| `SettingsRow` | A settings row with a name, an optional second line, an optional icon, and a control[^issue-131] | Name, second line, icon, control, variant | `ToggleRow`, `NumberToggleRow`, `SelectRow`, `SliderRow`, the shortcut row, and the account page |
| `FailureText` | A line of failure text under a control. It is announced as an alert unless the control already describes itself with it | Text, id, whether to announce | `RowFailure`, token login and `PatternField` |
| `SuccessText` | A line beside a button that says a save succeeded, with a check mark. Screen readers announce it when it appears. | Text, or nothing | Settings |
| `WarningText` | A warning in primary text with a triangle icon. Screen readers announce it when it appears.[^issue-482] | Text, or nothing | General settings[^issue-485] |
| `RowFailure` | Places a `FailureText` under a settings row to explain why its control had no effect[^issue-175] | Text | The shortcut row, the launch at login row, the pattern list, and the account page[^issue-400] |
| `Card` | A bordered group of rows with a divider between them | Rows | Every settings page |
| `Caption` | Explanatory text at 11 in secondary text | Text, element, weight | Settings, the login screen, and the panel |
| `ToggleRow` | A name, an optional second line, and a switch | Name, second line, value, optional switch label | Settings |
| `NumberToggleRow` | A settings row where the viewer types a number and uses a switch.[^number-toggle] The right side holds a `NumberField`, the unit in a `Caption` and the switch, in that order.[^issue-520] | Name, optional second line and icon, unit, value, minimum, maximum, switch state, commit and toggle handlers | Fade old pull requests in General[^issue-523] |
| `Avatar` | An account image or the uppercase first letter of the login if the image is missing or fails to load[^issue-387] | Image URL, login, size | The account page and `ActorActionLine` |
| `SelectRow` | A name, an optional second line, and a list to choose from | Name, second line, options, value | Language and Panel sections in General |
| `SliderRow` | A settings row with a slider between two captions on the right. The row name labels the slider.[^issue-482] | Name, start and end labels, whole number from 0 to 100, change and commit handlers, optional icon | General settings[^issue-485] |
| `SettingsPage` | The frame of a settings page: a title row with optional tools, and a body that scrolls | Title, tools | Every settings page |
| `SettingsSection` | A headed part of a settings page, with an optional note under the heading | Heading, note, content | Every settings page |
| `TitleBarStrip` | Room for the macOS window buttons. It drags the window, and draws nothing on other systems or in the panel | Nothing | The settings sidebar, settings while they load, and `ErrorBoundary` |
| `MutedMark` | The mark for a muted repository | An optional ID | Inside `RowSummary`, `PullRequestRow` and `SectionHeader` |

The type names in the "Receives" column are fields of the display tree. They are transfer types generated from the Rust definitions and named after the value objects they carry. The value objects themselves never reach the screen.

The panel passes the selected tab's sections to `SectionList`, or both lists while search is open. Heading IDs include the tab so the same heading can appear twice. The only difference between the views is how the domain layer cuts sections when it builds the tree. The screen code has no branch per view.

`SectionList` compares each row's optional fade time with the current time used for the short time. It sets `faded` when the current time reaches or passes the fade time.[^issue-522]

# Behavior of the controls

The shared controls follow these rules in the panel and settings.[^issue-27]

- `NumberField` requests a numeric keyboard. It is 55 wide and 21 tall, with a corner radius of 5 and right-aligned tabular digits at 13 (designer's call).[^issue-520]
- Typing or pasting edits the draft without committing it. `NumberField` converts full-width digits to ASCII and ignores changes that leave a non-digit or more digits than the maximum has. A new `value` leaves the draft intact (designer's call).[^issue-520]
- While an input method is composing, `NumberField` leaves the text alone and ignores Enter. When composition ends, it applies the same digit rules and restores the previous text if the result is invalid. A composition that ends without changing the text leaves the field as it was (designer's call).[^issue-520]
- Enter or loss of focus commits a number once if it falls within the bounds, including either endpoint, and differs from `value`. The field then shows the current `value` again. Empty or out-of-range input also returns to `value` without a commit (designer's call).[^issue-520]
- In `NumberToggleRow`, the row name followed by the unit labels the field. The row name alone labels the switch. The second line, when present, describes both controls. Switching off disables the field, which discards any draft and shows `value` at 45% opacity (designer's call).[^issue-520]
- `SliderRow` reports every value change. It commits the value when the viewer releases the pointer after a change or presses a key that moves the thumb.[^issue-482]
- `SuccessText` and `WarningText` use `AnnouncedText` to keep the same status region mounted even when it is empty.[^issue-482]
- `SearchField` shows the match count once the query contains a character other than a space (designer's call).
- In the [panel](panel.md#search) and settings, pressing Esc in the search field closes it and clears the query, just like the close button. In settings, focus returns to the search button. In the panel, the input stays mounted when only the button is visible. Closing search or clicking a panel control focuses the input so an input method can start composing there (designer's call).
- `UndoToast` hides itself when the user chooses "Undo" or the timer expires (designer's call). When the timer expires, the toast tells the screen whether "Undo" had focus (designer's call). The screen shows the next message in a new toast (designer's call).
- A disabled `Button` is drawn at 45% opacity, as a dimmed preview is (designer's call).
- `PanelFooter` reads "Updated just now" for the first minute after an update (designer's call). While fetching fails, it reads "Last updated 12:04" instead, using a 24-hour clock in the viewer's locale (designer's call). During a sync after the first, a progress mark and "Updating..." replace the time.[^updating-text] Screen readers get the text only as the name of the progress mark (designer's call).
- `PullRequestRow` gives `RowReference` the `tertiary` tone in an open row, where the repository name keeps secondary text.[^open-row-layout] A highlighted part also uses secondary text for contrast (designer's call). A closed row with a repeated title uses the same tone (designer's call). A row without a summary uses the `secondary` tone for the entire reference (designer's call).
- A row without a summary in `PatternPreview` keeps the title on one line even with a pattern highlight (designer's call). It shows its reference on the second line and has no triangle. Clicking the row opens the pull request.
- A rejected pattern preview carries no result. [Settings](settings.md) keeps the last valid result visible but dimmed. The screen passes that result to `PatternPreview` with `dimmed` set to true (designer's call).

# Rules for components

- Components make no decisions. Category, count, order, and merge readiness arrive in the display data and are drawn as given.
- A component draws an empty list as nothing. It never fails on one. (designer's call)
- Color is never the only signal. Every action and status has an icon and a label. In a tag, `ActionBadge` and `StatusLabel` apply the action or status color only to the icon.[^row-tags] The same rule applies to actor lines and `StatusLine` in the details (designer's call).
- `StatusLine` uses `status.join` to append the note about a failed non-required check to "Ready to merge" and to separate multiple blockers or reasons for waiting (designer's call).
- The tokens below map actions and merge readiness to colors in one place. No component contains a color value.
- A clickable element has two looks: selected and pressed. Hovering selects, as [Visual style](visual-style.md) describes.
- Screens import shared components only. Biome rejects imports and re-exports from `src/components/ui/` in `src/features/`.[^issue-7]
- A component holds no screen text. Every string comes from a message catalog, as [Languages](languages.md) describes.

# Built on shadcn/ui and Tailwind CSS

The user chose shadcn/ui and the latest Tailwind CSS for the screens.[^design-session]

- The shadcn/ui command line tool copies each part into `src/components/ui/` as source. The repository owns those files.
- A shared component wraps one or more shadcn/ui parts and fixes its variants. The expected pairs are in the table, and the builder may choose differently.
- The Tailwind theme holds the tokens. Spacing, type, and radius come from [Visual style](visual-style.md). `pnpm check` rejects arbitrary Tailwind values such as `p-[7px]` and arbitrary breakpoint, media and supports variants under `src/`. State selectors such as `data-[state=open]:` are allowed.[^issue-7]
- The theme variables shadcn/ui defines (background, foreground, primary, muted, border, ring, radius) belong to the meaning tier below. The action and merge readiness tokens are added next to them.
- If the list is built on the shadcn/ui Command part, its own filtering is switched off. The match rule lives in the domain layer.

| Shared component | shadcn/ui part |
|---|---|
| `SearchField`, `PatternField`, `PasswordField`, `NumberField` | Input |
| `SegmentedControl` | Tabs |
| `CollapsibleHeading` | Collapsible |
| `ActionBadge`, `SequenceTag`, `Tag` | Badge |
| `Avatar` | Avatar |
| `Banner` | Alert |
| `ToggleRow` | Switch |
| `NumberToggleRow` | Input through `NumberField`, Switch |
| `SelectRow` | Select |
| `SliderRow` | Slider |
| `SectionList` | Scroll Area |
| Placeholder rows during the first sync | Skeleton |
| Buttons in the footer and in settings | Button |

# Variants

| Component | Axis | Values |
|---|---|---|
| `ActionBadge` | Action | Review requested, replied, changes requested, approved |
| `Tag` | Content | An icon and a label, a label alone, or an icon alone |
| `CollapsibleHeading` | Kind | Section or group |
| `SearchField` | State | Closed (a button), or open (a field) |
| `StatusLine` | Merge readiness | Ready, blocked, waiting |
| `PullRequestRow` | Details | Closed, open or absent in the settings preview |
| `PullRequestRow` | Indent | None, or inside a group |
| `PullRequestRow` | Fading | Normal or [faded](visual-style.md#faded-rows).[^faded-rows] Selected and open rows always look normal (designer's call). |
| `Banner` | Kind | Notice, failure |
| `SettingsRow` | Variant | Default, account (the name at 15 semibold), or field (aligned to the top, so a reason under the field does not move it) |
| `Caption` | Weight | Regular, medium |

# Design tokens

Color, spacing, and type size are defined in three tiers. Components refer to the third tier only. [Visual style](visual-style.md) gives the raw values for spacing, type, and radius, and they are defined once, in the Tailwind theme.

| Tier | Example | Role |
|---|---|---|
| 1. Raw value | `blue-500`, `space-2` | The value itself |
| 2. Meaning | `action-approved`, `status-blocked`, `text-secondary` | What it is used for |
| 3. Component | `action-badge-approved-icon`, `status-line-blocked-icon` | Which part of which component uses it |

The meaning tier defines at least these.

| Subject | Tokens |
|---|---|
| Action | Review requested, replied, changes requested, approved |
| Merge readiness | Ready, blocked, waiting |
| Surface | Panel background, section heading background, selected row |
| Text | Primary, secondary, tertiary for panel times, the row triangle[^tertiary-text] and parts of the reference[^open-row-layout], and faint for input placeholders and faded rows in light appearance |
| Marks | New-activity dot, selection ring, search highlight |

The component token `progress-pie-merged` maps to `action-approved`, and `progress-pie-reviewed` maps to `action-review-requested`.[^issue-497]

The panel uses `row-selected-bg` for the pale blue fill and `row-selection-ring` for the blue ring.[^panel-first-look] The settings window overrides these tokens with opaque gray and the separator color.[^macos-settings] The contents of a selected row keep their colors. Group counts use `tag-text`. Section counts and sequences use `row-secondary-text`. Search matches use `search-highlight-bg` even inside a selection.

Light and dark appearance follow the OS setting. In `src/tokens/`, `darkAppearance.ts` computes the dark colors and the lowest contrast ratio for text, icons and progress pies from the background and text levels in [Visual style](visual-style.md#dark-appearance). It uses `contrast.ts` to blend layers and measure contrast. The first `:root` block in `theme.css` sets the `--dark-*` defaults for two levels of 50. Only the dark meanings read those variables. Components use the same tokens in either appearance.

The user chose the look of `Tag`: a hairline border, no fill, a colored icon with its own shape, and secondary text.[^issue-495] Its component tokens are `tag-border`, which maps to `border`, and `tag-text`, which maps to `text-secondary`.

A `Tag` is 20 tall, also when it holds an icon alone. Its corner radius is 13, its side padding is 8, or 5 with `iconOnly`, and the icon sits 3 from the label. It is never wider than its container. It keeps its full width unless `shrink` is set. It does not cut its own text, so a label that should end in an ellipsis brings its own `truncate`.[^issue-495]

# Accessibility

These are acceptance criteria.

- Every action can be done with the keyboard alone. [Panel](panel.md) lists the keys.
- The selected element is recognizable by something other than hue: a filled background with an inner ring. In an open row whose title is selected, the ring surrounds the whole card.[^open-row-highlight]
- The group heading button reads the pie label, group key, count tag and repository name in that order, with a space between parts. It skips absent parts (designer's call).
- The panel title button includes the sequence and the blocker, muted and new-activity marks in its accessible name.[^row-summary] It uses `aria-labelledby` to read the parts present in this order (designer's call). The sequence comes first, followed by the title, action or status, name, blocker mark, muted mark, time and new-activity mark. When the row opens, `aria-labelledby` still points to the action or status and any name inside the hidden summary. It leaves out the blocker mark, and the muted mark beside the reference keeps the same ID.[^open-row-layout] A row flagged to show its reference adds it last, including "yours" when applicable. The blocker mark has the image role and uses the short blocker labels joined with `status.join` (designer's call).[^row-summary] On rows with a summary, both the title button and the triangle report whether the details are open. The triangle has its own name. Its target is 26px wide and spans the height of the closed row.
- A screen reader reads actor, action, title, then time on each actor line. For example, it reads "mika, changes requested, Fix token refresh race, 5m" (designer's call).
- Text, icons and progress pies must reach a contrast ratio of at least 4.5:1 in light appearance and at the default dark levels. Faded rows in dark appearance are exempt.[^faded-rows] Other dark levels can fall below that threshold. When they do, [General settings](settings.md#general) warns the viewer.[^issue-485]
- With the OS "reduce motion" setting on, nothing animates.
- Text size follows the OS setting. The full title and detail lines can wrap in an open row. A highlighted panel title also wraps in a closed row (designer's call).[^row-summary] The tags stay on one line. The time stays at the right end of the first title line.[^row-tags]

[^updating-text]: Design session with the user (2027-01-01)
[^group-heading]: Design session with the user (2027-01-01)
[^issue-485]: User decision on dark appearance sliders and the contrast warning, issue #485, 2027-01-01
[^panel-first-look]: User decisions on the panel's first look
[^macos-settings]: User decision on the macOS look of the settings window
[^design-session]: User decisions from the design session
[^issue-27]: Shared controls, issue #27
[^issue-7]: Design tokens, Tailwind theme, and shadcn/ui parts
[^issue-131]: Shared settings row, card, and caption, issue #131
[^issue-133]: One collapsible heading and selection read from the ancestor, issue #133
[^issue-175]: Settings: say when log out fails, issue #175
[^issue-337]: Show the update banner in the panel, issue #337
[^issue-387]: Use one `Avatar` and one failure text component, issue #387
[^issue-400]: User decision to show launch at login and pattern save failures with `RowFailure`, 2026-12-31, issue #400
[^row-summary]: Design session with the user (2027-01-01)
[^issue-482]: Add a slider row and a warning line to the shared components, issue #482
[^issue-494]: Add the short time format for rows, issue #494
[^issue-495]: User decision on the look of the row tag, 2027-01-01, and its sizes, issue #495
[^row-tags]: Design session with the user (2027-01-01)
[^issue-497]: User request for a series progress pie, 2027-01-01, issue #497
[^faded-rows]: Design session with the user (2027-01-01)
[^open-row-highlight]: Design session with the user (2027-01-01)
[^issue-522]: Fade old rows in the panel, issue #522
[^number-toggle]: User decision to pair a typed number with a switch, 2027-01-01
[^issue-520]: Number field and switch in a settings row, issue #520
[^issue-523]: Add the fading setting to General settings, issue #523
[^issue-550]: Pass the reference to the screen in parts, issue #550
[^tertiary-text]: Design session with the user (2027-01-02)
[^open-row-layout]: Design session with the user (2027-01-02)
[^icon-stroke]: Design session with the user (2027-01-02)
