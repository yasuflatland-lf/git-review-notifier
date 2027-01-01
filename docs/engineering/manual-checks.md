---
type: Engineering Standard
title: Manual checks
description: How to check the app by hand on macOS, Windows, and Linux and record the results.
tags: [engineering, testing, platform]
status: draft
generated: { by: "codex/gpt-6.3-astra", at: "2027-01-01T05:58:30Z" }
sources:
  - id: issue-523
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/523
    title: "[6/6] Add the fading setting to General settings"
  - id: issue-522
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/522
    title: "[5/6] Fade old rows in the panel"
  - id: row-tags
    resource: Design session with the user (2027-01-01)
    title: User decisions on row tags and the short time
  - id: group-heading
    resource: Design session with the user (2027-01-01)
    title: Progress pie and count tag on group headings
  - id: issue-485
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/485
    title: User decision on dark appearance sliders and the contrast warning (2027-01-01)
  - id: panel-first-look
    resource: Design session with the user (2027-01-01)
    title: User decisions on the panel's first look
  - id: macos-settings
    resource: Design session with the user (2027-01-01)
    title: User decision on the macOS look of the settings window
  - id: issue-326
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/326
    title: "[9/9] Refresh the README, the screenshots and the product site"
  - id: issue-338
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/338
    title: Switch the update check on
  - id: issue-159
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/159
    title: Content security policy and a narrower capability for the screens
  - id: issue-37
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/37
    title: "[37/37] Manual checks on three operating systems"
  - id: optional-checks
    resource: Session with the user (2026-12-30)
    title: User decision that a release does not need the manual checks
---

A person can run these checks on macOS, Windows, and Linux at any time. A release does not need them.[^optional-checks] An agent prepares the checklist and pull request and enters only what a person reports. Each result names the OS version the tester used.[^issue-37]

# Preparation

- For checks 1 through 11, install bundles from a single run (Apple silicon or Intel on macOS, x86_64 on Windows and Linux). Use the latest weekly [Build workflow](ci.md#build) run on the default branch or a pull request's Build run if it produced bundles. For a chosen commit, use the Release workflow's draft release bundles or manual dry run artifacts.
- The bundles are not signed. On macOS, copy the app to Applications and run `xattr -dr com.apple.quarantine /Applications/git-review-notifier.app`. On Windows, if SmartScreen blocks the installer, choose "More info", then "Run anyway". On Linux, make the AppImage executable before starting it (designer's call).
- Include a Linux Wayland session. Note the desktop, session type, tray extension if any (especially on GNOME), and notification server. Check [Platform constraints](../architecture/platform-constraints.md) when comparing desktops.
- Have an input method and screen reader ready. Allow notifications and turn off Focus or Do Not Disturb.
- Use a GitHub account and an unmuted test repository. For [device login](../ui/onboarding.md#login-steps), use a build with an OAuth client ID and device flow enabled. Choose "Log in with GitHub", then "Copy and open browser" and approve the code. Alternatively, choose "Log in with a token" and paste a classic personal access token with the chosen scope.
- In the test repository, protect the target branch so that merging requires two approving reviews and a passing status check you can fail and rerun (designer's call). Arrange for two other people or accounts to approve your pull requests. Ask one to request your review, comment on your pull requests and request changes. For "Approved, waiting" in check 3, let the check pass and sync after the first approval, before the second. Wait for the first sync before creating events.
- In [Settings under Grouping](../ui/settings.md#grouping), choose "Add pattern", enter `TEST-{id}`, and choose "Add". Keep two open pull requests titled `TEST-1 first part` and `TEST-1 second part` in the same section so the panel shows a group (designer's call).

# Results

Start with empty cells for each run. Enter the outcome and OS version in each cell. On failure, describe what you saw and which step failed. Keep different Linux sessions distinct. Leave untried cases blank.

| Check | macOS | Windows | Linux |
|---|---|---|---|
| The tray icon shows the count, new activity and `!` | | | |
| The panel opens in the right place and hides on blur | | | |
| A notification appears for each kind, with its icon | | | |
| A click on a notification opens its target | | | |
| Typing with an input method opens the search field | | | |
| The global shortcut opens the panel (Wayland included on Linux) | | | |
| Launch at login works | | | |
| The whole panel can be used with the keyboard and a screen reader | | | |
| "Reduce motion" stops every animation, and a larger text size cuts nothing off | | | |
| Light and dark appearance match the visual specification | | | |
| The screens work under the content security policy | | | |
| The update notification appears once and the banner appears on each start | | | |

# Checks

The linked specifications give the expected behavior.

## 1. Tray states

On macOS, run this check on a dark and a light menu bar. At launch and after a sync, look for a bell with no square behind it, white on the dark menu bar and black on the light one. The bell should never show a dot. For new activity, check that the badge beside the bell is a solid circle in the same color, with digits you can see through and no outline. Expect a circle for one digit and a pill for two digits or `99+`. Check that the count appears only once.

| macOS state | Image | Text beside the image |
|---|---|---|
| Zero without new activity | Bell alone | None |
| Zero with new activity | Bell alone | None |
| 1 through 99 without new activity | Bell alone | Exact count |
| 1 through 99 with new activity | Bell and badge with the exact count | None |
| 100 or more without new activity | Bell alone | `99+` |
| 100 or more with new activity | Bell and `99+` badge | None |
| Cannot fetch, even with new activity | Bell alone | `!` |

On each OS, close the panel and have someone request your review directly on a new pull request. After sync, look for a higher [tray count](../ui/tray-icon.md#states). On macOS, check the badge. On Windows, look for the count in the icon and a small dot. On Linux, look for the count beside the icon and a small dot on it. Open and close the panel. Check that the count returns to plain text on macOS and the dot clears on Windows and Linux.

Trigger new activity again. With the badge or dot visible, disconnect and use "Refresh" until [three consecutive fetches fail](../ui/onboarding.md#messages-when-fetching-fails). Expect `!` in place of the count, with no badge or dot. Reconnect and refresh. After a successful sync, check that `!` disappears and the icon and count match the current activity.

## 2. Panel position and focus

On macOS and Windows, left-click the [tray icon](../ui/tray-icon.md#form-on-each-os). Look directly below it on macOS and directly above it on Windows. On Linux, check that a left click does not toggle the panel. Right-click and choose "Open". Look at the top right of the work area. Click another window and check that the [panel](../ui/panel.md#what-a-click-does) hides.

On macOS and Windows, open the panel again, then left-click the tray icon once more. Check that the panel closes and stays closed. Repeat with a long press.

## 3. Notification kinds and icons

Allow a sync between [events](../domain/activity-events.md). Compare each banner's two lines and image with [Notifications](../ui/notifications.md). On macOS look for the image to the right of the text.

| Kind | How to trigger it | Expected icon |
|---|---|---|
| Review requested | Have the author request your review directly. | Blue pull request mark |
| Replied | Ask for a comment on your pull request. | Blue reply arrow |
| Changes requested | Ask for a review requesting changes. | Blue pull request mark |
| Approved | Get separate approvals with the pull request ready, blocked and waiting. Check the readiness text each time. | Green check circle in all three cases |
| Became blocked | Fail a required check while the pull request stays in "Approved". | Blue pull request mark |
| Became mergeable | Rerun the check successfully to clear the last blocker while still in "Approved". | Green pull request mark |
| Absence summary | Quit for at least five minutes, have someone comment on your pull request, then relaunch. Expect only the summary. | Blue pull request mark |

## 4. Notification targets

Click each [notification body](../ui/notifications.md#what-a-click-opens) before it disappears. Compare the browser destination with the [event target](../domain/activity-events.md#kinds-of-event). Expect the oldest new comment for a reply, the review for changes requested, the [blocker's target](../domain/merge-readiness.md#blockers) for a new blocker, and the pull request for other single events.

Between two syncs, arrange several events on one pull request. Expect the earliest comment or review target, otherwise the pull request. Have one author request your review on several pull requests in one sync. Both that batch and the absence summary should open the panel.

## 5. Input method

With [panel search](../ui/panel.md#search) closed, start composing a title word. Check that the field opens, keeps focus and preserves the first character. Choose a candidate. Expect filtering only after you commit the text. Press Esc to restore the full list.

## 6. Global shortcut

In [Settings under General](../ui/settings.md#general), select "Shortcut to open the panel" and press an unused modifier and key together. Focus another app. Press the shortcut twice to [open and close the panel](../ui/panel.md#keyboard). Repeat under Wayland. Note any message under the field.

## 7. Launch at login

Turn on "Launch at login" in [Settings under General](../ui/settings.md#general). Sign out of the OS and back in. Look for the tray icon without starting the app yourself. Turn the setting off and repeat. Expect no automatic launch.

## 8. Keyboard and screen reader

Enable the screen reader and use only the [panel keys](../ui/panel.md#keyboard). Switch between "To do" and "Watching" with Tab and Shift+Tab. Search for text that appears in both tabs. Check that "To do" matches come first and Tab keeps focus in search. Close search, switch to "Watching" and reopen the panel. Check that it starts on "To do". Repeat with "By repository" selected in General settings. Move with Up and Down, collapse and expand sections and groups with Left and Right, and use Enter on rows, actor lines, status lines and any banner button. Hold Command on macOS or Ctrl elsewhere. Try F for search, R for Refresh and comma for Settings. Use Esc to close search, then the panel.

Open one row, then start a search. Close that row and open another. Change the query and check that the rows keep those choices. Select a detail in the second row and close search. Check that the first row opens again and the second closes with its title selected (designer's call).[^panel-first-look]

Search for a word near the end of a long title. Check that the closed row shows the entire title and the triangle lines up with the first line. Listen for the [parts of the title button's name](../ui/components.md#accessibility), including the sequence and any marks (designer's call).[^panel-first-look]

Check that the selection stays visible with a fill and inner ring. Listen for [actor, action, title and time](../ui/components.md#accessibility) in that order on each actor line.

## 9. Motion and text size

Enable the OS "Reduce motion" setting. Open and close search, switch tabs, expand groups and refresh. Check for [no animation](../ui/components.md#accessibility) throughout. Increase the OS text size and inspect long titles, actor lines and status lines. Expect larger text and wrapping without clipping.

## 10. Appearance

Restore normal text size. Run these checks in light and dark mode. Compare notifications with the [reference mock](../ui/assets/prototype.html) for the same OS. Check the login screens, panel and settings against [Visual style](../ui/visual-style.md).

In Settings, select General. Change the number of days for "Fade old pull requests" and press Enter. Open the panel, then restart the app. Check that General still shows the number you entered. Switch fading off and open the panel again. Check that every row looks normal.[^issue-523] Turn fading back on before checking faded rows.

In dark appearance, open Settings and select General. Drag both sliders and check that the colors follow the thumbs. Move the background to the lightest end and check for a warning. Release the sliders and note both levels. Open the panel and check its colors. Restart the app and check that both levels and the panel colors persist. Switch the OS to light appearance and move both sliders again. Check that the light colors stay the same in both windows. Choose "Reset to default" and check that both sliders return to 50.[^issue-485]

In the panel, move the pointer and use the arrow keys. Check for a pale blue fill and blue inner ring on the opaque panel.[^panel-first-look] Check for separate rounded tags around the action or status, the name and any blocker icon in the row summary. Open the row. In the details, actions and statuses should have icons and plain labels without tags. Only the icons should carry the action or status color.[^row-tags] Group counts should appear in tags and section counts as plain text.[^group-heading]

In both light and dark appearance, clear the search field and find a closed row without a new-activity dot whose shown time is older than the fade setting. Check that the row is [faded](../ui/panel.md#faded-rows).[^issue-522] Select it and check that it looks normal. Open it, move the selection elsewhere and check that it still looks normal. Close it and move the selection away to see it fade again (designer's call).

In Settings, check the 15px page titles, section headings and white cards in light mode. Select a sidebar item and a pattern, then point at a result row. Each should have a gray fill. In both windows, check that selection leaves text, icons, avatars, counts, sequences and highlights unchanged. Open a select menu and check for an accent fill, white text and a white inner ring on the highlighted option. Primary buttons should keep the accent fill.[^macos-settings]

On macOS, check that the sidebar reaches the top of the window and that the window buttons are level with the page title. Drag the window by the top of the sidebar, then by the page title. Double-click each and expect the window to zoom. Under Muted, type in the search field and select its text with the pointer. Expect the window to stay still. Enter and leave full screen and check that the window buttons return to their place. Put another window in front, then drag Settings from behind it and record whether it moves. On Windows and Linux, check that the OS title bar is there and that the sidebar starts below it.

## 11. Screen restrictions

Install a bundle built from this change or a later revision.[^issue-159] Log in and check that the panel lists pull requests with avatar pictures. Scroll the list and check that it has a single scroll bar. Click a row and check that the pull request opens in the browser.

Open Settings. On the General page, open the language select, change the language and change it back. Mute a repository and unmute it. Check that the panel reflects each change immediately. Log out and log in again.

If anything stays empty or does not respond, build with `pnpm tauri build --debug`. Open the web inspector and record any console lines that mention the content security policy or a missing permission.

## 12. Update notice

This check needs a published stable release newer than `0.0.1` and a deployed `latest.json` that lists it.[^issue-338]

1. Quit the app. Move any existing `update.json` out of the app data directory. It remembers which version the app already announced.
2. In `src-tauri/Cargo.toml`, lower `version` under `[workspace.package]` to `0.0.1` locally. Do not commit the change.
3. Run `pnpm tauri dev` from the repository root. Stay logged in for at least ten seconds. Expect one [update notification](../ui/notifications.md) and a banner in the panel. Choose "Download" and check that the browser opens that version's release page.
4. Quit and run `pnpm tauri dev` again. Leave the new `update.json` in place. Expect the banner as soon as the panel opens. Wait at least ten seconds while logged in and check that no second notification arrives.
5. Quit the app. Restore the original version and undo any resulting changes to `src-tauri/Cargo.lock`. Remove the test file and put back any earlier `update.json`.

# Wake and network return

Try each [sync trigger](../architecture/sync-strategy.md#triggers) separately on each OS. Before each trial, wait for a successful sync, then open and close the panel. Confirm that the macOS badge or the Windows or Linux dot has cleared. First put the machine to sleep for more than ten seconds, then wake it. In a second trial, disconnect all network routes, wait a few seconds and reconnect. In each trial, while the machine is asleep or offline, have the second account post a new comment on a pull request you wrote. Return well before the next 60-second sync. Without opening the panel or refreshing, watch for a notification or a sign of new activity in the tray. On Windows and Linux, look for a dot. On macOS, look for a badge only if the count is above zero. Expect an immediate sync. Record both outcomes and OS versions below the table.

# Applying the results

Record OS limitations in [Platform constraints](../architecture/platform-constraints.md). The last column names the row under [Confirm with a prototype first](../product/open-questions.md#confirm-with-a-prototype-first).

| Check | Owning document | Open question row |
|---|---|---|
| 1. Tray states | [Tray icon](../ui/tray-icon.md#states) | None |
| 2. Panel position and focus | [Tray icon](../ui/tray-icon.md#form-on-each-os) | None |
| 3. Notification kinds and icons | [Notifications](../ui/notifications.md#icon) | A notification icon that differs by kind (green for approved and mergeable, the reply arrow for a reply), per OS |
| 4. Notification targets | [Notifications](../ui/notifications.md#what-a-click-opens) | Detecting a click on a notification, per OS |
| 5. Input method | [Panel](../ui/panel.md#search) | Opening the search field by typing with an input method |
| 6. Global shortcut | [Settings](../ui/settings.md#general) | Global shortcuts under Wayland |
| 7. Launch at login | [Settings](../ui/settings.md#general) | None |
| 8. Keyboard and screen reader | [Panel](../ui/panel.md#keyboard) | None |
| 9. Motion and text size | [Shared components](../ui/components.md#accessibility) | None |
| 10. Appearance | [Visual style](../ui/visual-style.md#selection-and-surfaces) | Moving the macOS settings window while it is in the background; The OS title bar of the settings window on Windows and Linux |
| 11. Screen restrictions | [Layers](../architecture/layers.md#what-the-screens-may-load-and-call) | The app's own origin; The `ipc:` scheme in WebKitGTK; GitHub avatar host |
| 12. Update notice | [Update check](../architecture/update-check.md) | None |
| Wake and network return | [Sync strategy](../architecture/sync-strategy.md#triggers) | Wake and network return |

For each confirmed behavior, state what worked and on which OS versions in the owning document. Where a capability is unavailable, apply the fallback in that row, document it and open a follow-up issue if code must change. Remove each row once all affected platforms have a confirmed result or an applied fallback. Leave code signing, notarization and the product name in Open questions.[^issue-37]

# Capturing the published images

Use the running app with sample data for the README and product site.[^issue-326]

1. Run `pnpm dev:mock` at the repository root. Open [the panel](http://localhost:1420/) in Chrome.
2. Set the viewport to 377 x 610 CSS pixels at a device pixel ratio of 2. For transparent corners, use the Chrome DevTools Protocol command `Emulation.setDefaultBackgroundColorOverride` with `{"color":{"r":0,"g":0,"b":0,"a":0}}`.
3. In DevTools, emulate the table's `prefers-color-scheme` and block requests to `github.com` so the panel shows initials instead of real avatars.
4. In a separate tab, open [mock settings](http://localhost:1420/?window=settings). Under General, choose the language and set "Panel sections" to "For you".
5. Reload the panel. Select "To do" and collapse PLA-482. Select the first row and press Right to open its details. For the Japanese image, use DevTools to replace the English sample titles and reply excerpt with Japanese text before capture.
6. Start at the top of the viewport and capture only the height of `.panel-surface`. Leave no transparent strip below the panel. The current images are 754 x 1170 pixels. The panel image's `height` attribute in `site/src/components/ProductPage.astro` must match the image height in pixels. Keep the site's menu bar count equal to the "To do" count and check that the README and site alt text describe the images.

| File | Appearance | Language |
|---|---|---|
| `docs/screenshots/panel.png` | Light | English |
| `docs/screenshots/panel-dark.png` | Dark | English |
| `site/public/panel-en.png` | Light | English |
| `site/public/panel-ja.png` | Light | Japanese |

`docs/screenshots/notifications.png` illustrates OS notifications. Do not capture it from the browser. A person at a Mac takes any capture that needs the native window or an OS notification. List those captures in the pull request.

[^row-tags]: User decisions on row tags and the short time
[^group-heading]: Progress pie and count tag on group headings
[^issue-485]: User decision on dark appearance sliders and the contrast warning, issue #485, 2027-01-01
[^panel-first-look]: User decisions on the panel's first look
[^macos-settings]: User decision on the macOS look of the settings window
[^issue-326]: Refresh the README, the screenshots and the product site, issue #326
[^issue-37]: Manual checks on three operating systems, issue #37
[^optional-checks]: User decision that a release does not need the manual checks
[^issue-159]: Content security policy and a narrower capability for the screens, issue #159
[^issue-338]: Switch the update check on, issue #338
[^issue-523]: Add the fading setting to General settings, issue #523
[^issue-522]: Fade old rows in the panel, issue #522
