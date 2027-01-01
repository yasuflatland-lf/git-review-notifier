---
type: UI Spec
title: Settings
description: The settings window for grouping, muted repositories, bots, language, panel sections, fading, dark appearance, startup, and the shortcut.
tags: [ui, settings, grouping]
generated: { by: "codex/gpt-6.3-astra", at: "2027-01-01T05:58:30Z" }
sources:
  - id: number-toggle
    resource: Design session with the user (2027-01-01)
    title: User decision to pair a typed number with a switch
  - id: issue-523
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/523
    title: "[6/6] Add the fading setting to General settings"
  - id: faded-rows
    resource: Design session with the user (2027-01-01)
    title: User decisions on faded rows and contrast in dark appearance
  - id: issue-485
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/485
    title: User decision on dark appearance sliders and the contrast warning (2027-01-01)
  - id: macos-settings
    resource: Design session with the user (2027-01-01)
    title: User decision on the macOS look of the settings window
  - id: pattern-confirm
    resource: Design session with the user (2027-01-01)
    title: User decision on confirming a pattern
  - id: issue-402
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/402
    title: "[31/50] Move shortcut normalization and display out of the settings screen"
  - id: issue-400
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/400
    title: "[29/50] Show command failures in the settings window through one helper"
  - id: issue-388
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/388
    title: "[17/50] Remove the unreachable path that clears the shortcut"
  - id: issue-319
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/319
    title: "[2/9] Move the view choice from the panel header to General settings"
  - id: issue-175
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/175
    title: "Settings: say when log out fails"
  - id: design-session
    resource: Design session with the user (2026-12-29)
    title: User decisions from the design session
---

Settings is a normal window opened from the footer of the [Panel](panel.md) or from the [Tray icon](tray-icon.md) menu. A list of pages is on the left and the selected page on the right. The app saves most changes immediately. It saves a grouping pattern when the viewer confirms it[^pattern-confirm] and a slider drag when the viewer releases the thumb.[^issue-485] A settings window opened during a sync shows the settings right away (designer's call).

The app saves settings in a separate JSON file for each account and records the current account in `current-account.json`. Both use format version 1. If the app cannot read or validate a file or does not recognize its version, it logs a warning and treats that file as missing (designer's call). Before treating an unreadable settings file as missing, the app appends `.unreadable` to its name, replacing any earlier file with that name (designer's call).

Every page has the same frame: a title row and a body that scrolls beneath it. [Visual style](visual-style.md) gives the sizes.

On macOS the page is drawn under a transparent title bar, so the sidebar holds the window buttons.[^macos-settings] Dragging the top of the sidebar or the title row moves the window, and a double-click there zooms it. Controls in the title row keep working as controls. The top of the window also drags while settings load and when the screen fails to draw (designer's call). Windows and Linux keep the OS title bar.

# Pages

Each page is built from sections. A section has a heading, a note where that helps, and its rows in a card.[^macos-settings]

| Page | Content |
|---|---|
| Grouping | Register, reorder, and preview patterns |
| Muted | The repositories whose notifications are switched off |
| Bots | The bots seen so far, and whether each is treated like a human |
| General | Language, panel sections, fading, dark appearance, launch at login, and the shortcut |
| Account | The logged-in account, its permission, and log out |

# Grouping

The viewer registers several patterns because title formats change.[^design-session] [Grouping](../domain/grouping.md) defines the rules.

```
Patterns
+--------------------------------------------------+
| :: PLA-{id} {n}/{total}                     [On] |  pattern list
| :: [PLA-{id}] ({n} of {total})              [On] |  (tried from the top)
| :: OPS-{id} part {n}                       [Off] |
+--------------------------------------------------+
Patterns are tried from the top...   [+ Add pattern]

Selected pattern
+--------------------------------------------------+
| Format                 [ PLA-{id} {n}/{total}  ] |  input field
| Text up to {id} is                               |
| the group name...                                |
|--------------------------------------------------|
|                        ✓ Saved   [Cancel] [Save] |
+--------------------------------------------------+

Result on your open pull requests
+--------------------------------------------------+
| 3 pull requests group under PLA-482              |
|   [PLA-482 3/3] Wire retry into webhook sender   |  matched part is tinted
|   [PLA-482 2/3] Add retry policy type            |
|   [PLA-482 1/3] Extract backoff helper           |
| 4 pull requests did not match                    |
+--------------------------------------------------+
```

| Action | Result |
|---|---|
| Typing in the input field | The result updates on each keystroke. Nothing is saved, and the list keeps the saved text. |
| Save, or Enter in the input field | Saves the pattern. The list changes once the save succeeds. |
| Cancel | Restores the saved text. For a new pattern, closes the field and selects the previous pattern again. |
| Dragging a row | Changes the priority. By keyboard: select the row and press Alt with Up or Down. |
| Switching a pattern on or off | A pattern that is off is not tried. It stays in the list. |
| Clicking delete on a row | Removes the pattern. "Undo" appears for five seconds. |
| Add pattern | Opens an empty field labeled "New pattern" and moves to it. The list does not change. |
| Add, or Enter in the field of a new pattern | Saves the pattern at the end of the list, switched on, and selects it |

The page selects and previews the first pattern when it opens. Clicking a pattern selects it and shows its preview. The viewer can collapse a group or open a pull request from the result area (designer's call).

For a rejected template, the reason appears under the input field and wraps if it does not fit on one line, and the result area keeps its last valid content, dimmed. The reason text comes from the "Templates that are rejected" table in [Grouping](../domain/grouping.md).

The viewer confirms a pattern before it is saved.[^pattern-confirm] "Add" and "Save" are disabled while the field is blank, unchanged, or rejected, and until the preview of the typed text arrives. Enter does nothing in those cases, or while an input method is composing (designer's call). A new pattern shows no reason and no result while its field is blank (designer's call).

After a save, "Added" or "Saved" appears beside the buttons with a check mark.[^pattern-confirm] It stays until the viewer edits the text, selects another pattern, chooses "Add pattern", or leaves the page. Reordering, switching, and deleting show no such line because the list shows their result (designer's call).

Selecting another pattern, leaving the page, or closing the window discards unconfirmed text without asking (designer's call). Dragging another row and "Undo" select a row, so they discard it too. Switching or deleting another row keeps it, and so does choosing "Add pattern" again while a new pattern is open (designer's call). Reordering, switching, and deleting save the confirmed text of every row.

If the app refuses a save, a line under the pattern list says so. The saved patterns stay as they were.[^issue-400] The same happens when the app cannot write the settings file (designer's call). When the viewer confirms a pattern, the line appears for any failure and the typed text stays in the field (designer's call). The line stays until the next save (designer's call).

Deleting the selected row selects the next row, or the previous one if the deleted row was last. Focus moves to the selected pattern or to "Add pattern" if the list is empty. Undo restores the most recently deleted row at its previous position and selects it (designer's call).

The input field shows `{id}`, `{n}`, and `{total}` as tinted chips. The result area tints the part of each title that the pattern matched. The viewer can then check how the rule was read before relying on it.

The sentence "Patterns are tried from the top. The first match groups the pull request." sits under the pattern card, beside "Add pattern", and scrolls with the list.[^macos-settings] It is there because the order of this list changes the result and a list does not say so by itself.

With no patterns, nothing is grouped. The app ships with no patterns registered. The empty list reads "No pull requests are grouped." Only the list and "Add pattern" appear until the viewer chooses "Add pattern" (designer's call).

# Muted

The viewer picks the repositories that send no notifications and add nothing to the count.[^design-session] The tray icon shows no new activity from a muted repository. Its categorized pull requests appear in "Watching" with a muted mark. [Notifications](notifications.md) lists everything that stays silent.

The section "Repositories" has a note under its heading that says what the switch does. The heading and the note stay when no repository matches a search. The section lists every repository that has an open pull request involving the viewer, plus every muted repository, in alphabetical order by owner and then name, ignoring case (designer's call). Each row has the repository name, the number of its open pull requests, and a switch. Switching it on mutes the repository. A row keeps its place when its switch changes, so it never moves away from the pointer.

Search opens from an icon, as it does in the [Panel](panel.md).[^design-session]

- The title row ends with a search button. A click on it, Ctrl or Command with F, or typing a character opens the field in place. The page title stays where it is and the list does not move.
- The list narrows to the repositories whose name contains every word of the query. Case is ignored.
- The matched text is highlighted, and the field shows the number of matches.
- Esc, the close button, and "Close search" each close the field and clear the query. Leaving the page does the same.
- A switch changed inside a search result keeps the query and the focus.

Space does not open the field, so it can still toggle a focused switch (designer's call). Typing in another input, or composing text with an input method, does not open it either (designer's call). While the field is open, Ctrl or Command with F returns focus to it and keeps the query (designer's call). Esc closes it even when a switch has focus (designer's call).

| State | Display |
|---|---|
| No repository to list | "No repositories yet." |
| The query matches nothing | "No repository matches" followed by the query, and a "Close search" button |

# Bots

The section "Bots found so far" lists the bots found during syncs, each with a switch that treats the bot like a person. Every switch starts off.[^design-session] The note under the heading says that bot comments are ignored unless the bot is switched on. Comments from a bot that is switched on are handled like human comments in the [Attention rules](../domain/attention.md) and in [Notifications](notifications.md).

# General

The first card under "Display" lists Language, Panel sections and Fade old pull requests in that order.[^issue-523] The second card holds the dark appearance sliders.[^issue-485] "Startup and controls" holds the other two settings.[^macos-settings]

| Setting | Default | Notes |
|---|---|---|
| Language | Match system | A list with "Match system" first, then each language under its own name.[^design-session] Under "Match system", a second line names the language in use. [Languages](languages.md) defines the rest. |
| Panel sections | For you | Choose "For you" or "By repository". Changing the view updates the sections in both panel tabs.[^issue-319] |
| Fade old pull requests | On, 30 days | 1 to 365 days. The second line reads "Based on days without activity".[^issue-523] |
| Dark mode background | 50 | From 0 (Darker) to 100 (Lighter).[^issue-485] |
| Dark mode text | 50 | From 0 (Softer) to 100 (Sharper).[^issue-485] |
| Launch at login | On | Registers the app with the OS login items |
| Shortcut to open the panel | Not set | Pressing the button on this row starts recording (designer's call). |

The second line under "Panel sections" reads "Sections follow what you need to do" for "For you" and "Sections follow repositories" for "By repository" (designer's call).[^issue-319]

The viewer types the number of days and uses the switch to turn fading on or off.[^number-toggle] Pressing Enter or leaving the field saves the number. If the field is empty or the number is outside the range, the saved number reappears. Switching fading off disables the field and keeps the number for next time. If the command fails, the field and switch return to their saved values.[^issue-523]

Dragging either slider previews both levels in Settings without saving. The warning below the sliders changes as the thumb moves. It reads "Some text is hard to read with this combination." whenever the [lowest contrast](visual-style.md#lowest-contrast) falls below 4.5:1.[^issue-485] The warning ignores faded rows because their contrast falls below 4.5:1 even at the default dark levels.[^faded-rows]

Releasing the thumb saves both levels. A drag that ends where it started saves nothing. Arrow keys move the thumb by one step. Home and End move it to the minimum and maximum. Each key that moves the thumb saves both levels. "Reset to default" saves both defaults and is disabled when both levels are already at their defaults.[^issue-485]

Settings keeps the preview until the saved levels match it. An earlier save arriving during a new edit leaves the preview in place. If the latest save fails, the sliders and colors return to the saved levels. Leaving General also ends the preview. The panel closes when Settings takes focus and uses the saved colors the next time it opens.[^issue-485]

Both sliders work in light appearance. The light colors stay the same. The chosen levels take effect when the OS switches to dark appearance.[^issue-485]

If the system cannot change "Launch at login", a line under the row says so and the switch keeps its previous value. The line disappears when the viewer tries again or leaves the page.[^issue-400]

The app records the next key the viewer presses while holding Control, Alt, Shift, Command on macOS, or the Windows key on Windows (designer's call). It ignores modifiers pressed on their own and keys pressed without a modifier (designer's call). Pressing Esc, with or without modifiers, or moving focus away cancels recording (designer's call). Tab and Shift+Tab move focus as usual (designer's call).

A new recording replaces the shortcut. The app has no way to clear it.[^issue-388]

The app records the key by its position, so holding Option does not change which key it records (designer's call). The button names the key as a US keyboard labels it and shows punctuation keys as their characters (designer's call). macOS shows modifier symbols, while Windows and Linux show the key names joined with "+" (designer's call). The modifier symbols and key names are key cap labels, not translated copy, so they are written in one table in the screen code and not in the message catalogs (user decision, 2026-12-31).[^issue-402]

On Windows and Linux with a non-US keyboard layout, the registered key may differ from the one pressed. The registration library's code suggests this, but it remains unconfirmed in use. See [Open questions](../product/open-questions.md).

If the keys clash with another app, a line under the field says so. If the system cannot use the shortcut, the line says that the shortcut does not work on this system (designer's call). In both cases the previous shortcut stays in place. For any other failure, the shortcut stays unchanged and no line appears because there is no message for that failure (designer's call).

The sync interval is not a setting. [Sync strategy](../architecture/sync-strategy.md) defines the value.

# Account

The section "GitHub account" has two rows.[^macos-settings] The first shows the avatar, login name, and host of the logged-in account, with "Log out" beside them. The second shows the granted permission (private repositories included, or public only), with "Log in again with a different permission" beside it. Pressing that button starts a new login that asks for the permission the account does not currently have (designer's call). Starting this login opens the panel, which shows the code (designer's call).

If the system does not delete the login tokens, log out fails and the viewer stays logged in.[^issue-175] A line under the first row says so. It disappears when the viewer presses "Log out" again or leaves the page (designer's call).

The first version handles one account. There is no action to add another.[^design-session]

[^issue-485]: User decision on dark appearance sliders and the contrast warning, issue #485, 2027-01-01
[^macos-settings]: User decision on the macOS look of the settings window
[^design-session]: User decisions from the design session
[^pattern-confirm]: User decision on confirming a pattern
[^issue-319]: Move the view choice from the panel header to General settings, issue #319
[^issue-175]: Settings: say when log out fails, issue #175
[^issue-388]: User decision on replacing the shortcut, 2026-12-31, issue #388
[^issue-400]: User decision to show failed changes to launch at login and refused pattern saves, 2026-12-31, issue #400
[^issue-402]: Shortcut recording and key labels, issue #402
[^number-toggle]: User decision to pair a typed number with a switch, 2027-01-01
[^issue-523]: Add the fading setting to General settings, issue #523
[^faded-rows]: Design session with the user (2027-01-01)
