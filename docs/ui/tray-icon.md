---
type: UI Spec
title: Tray icon
description: Icon states, how the count is shown, and the differences between operating systems.
tags: [ui, tray, platform]
generated: { by: "codex/gpt-6", at: "2027-01-01T10:48:38Z" }
sources:
  - id: logo-color
    resource: Session with the user (2027-01-01)
    title: User decision to match the logo background to the Download button
  - id: count-badge
    resource: Session with the user (2026-12-30)
    title: User decision to show new activity as a black circle behind the count on macOS
  - id: template-image
    resource: Session with the user (2027-01-01)
    title: User decision on the color and size of the macOS menu bar icon
  - id: icon-design
    resource: Session with the user (2026-12-30)
    title: User decision on the app and menu bar icon
  - id: tauri-tray
    resource: https://v2.tauri.app/learn/system-tray/
    title: Tauri v2, System Tray
  - id: tauri-tray-api
    resource: https://docs.rs/tauri/latest/tauri/tray/struct.TrayIcon.html
    title: tauri crate, TrayIcon
  - id: issue-322
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/322
    title: "Review follow-up, issue #322"
---

The tray icon sits in the macOS menu bar, the Windows notification area, and the Linux tray. A glance at it tells the viewer whether they need to act. A left click toggles the [Panel](panel.md) on macOS and Windows.

# App icon and macOS menu bar

The app icon and site logo show a white bell on a rounded square, with a pull request mark cut out of the bell and sound waves beside it. The square and the mark match the purple of the site's Download button (`#4b1e78`).[^logo-color] The macOS menu bar icon is the same bell without the square. The 18° tilt and the 89 to 55 ratio between the widths of the bell and the pull request mark are part of the drawing.[^icon-design]

The macOS menu bar icon is a template image from startup through every sync. macOS draws it white on a dark menu bar and black on a light one, so it matches the icons beside it.[^template-image] Only the transparency of the image counts, so the pull request mark is a hole in the bell. The bell and its sound waves are 20 pt wide.[^template-image]

On macOS the icon never shows a dot. New activity puts the count in a solid circle beside the bell.[^count-badge] The circle has the color of the bell, and the digits are holes in it.[^template-image] The menu bar title is plain text and cannot carry a background.[^tauri-tray-api] The app draws the badge into the image and leaves the title empty, so no separate text appears beside the icon.

The badge takes a pill shape for two digits and `99+` (designer's call). When the count is zero, the bell alone appears and nothing indicates new activity (designer's call).

Only [review-bell.svg](assets/review-bell.svg) is edited by hand. From this source, `tools/review-bell/render.mjs` generates [review-bell-menu-bar.svg](assets/review-bell-menu-bar.svg) and `tools/tray-icons/render.mjs` renders the plain 44 × 44 px bell and 100 wider images with badges for 1 through 99 and `99+` ahead of time.

# States

| State | Appearance | Meaning |
|---|---|---|
| Nothing to do | The icon alone, with no number | "To do" is empty. "Watching" can still have rows. |
| Your turn | The icon and the badge count | The count equals the number of pull requests in "To do" before filtering. [Attention rules](../domain/attention.md) defines the count. |
| New activity | macOS shows a badge for a nonzero count. Windows and Linux add a small dot. | An event arrived in either tab outside the muted repositories since the panel was last closed. A reply in "Watching" can signal new activity without increasing the count.[^issue-322] |
| Cannot fetch | The icon and `!` | The panel shows a fetch failure, or the viewer is logged out or must log in again (designer's call) |

A count above 99 is shown as `99+`. Closing the panel returns the macOS count to plain text and clears the dot on Windows and Linux. When the app cannot fetch, `!` takes precedence over the count, badge and dot (designer's call).

# Form on each OS

The same content opens from whichever entry point suits the OS. The entry point differs between systems, and the panel that opens is the same.

| | macOS | Windows | Linux |
|---|---|---|---|
| Left click | Panel directly below the icon | Panel directly above the icon | Use "Open" in the right-click menu |
| Right click | Menu | Menu | Menu |
| Count | Drawn into the image beside the bell for new activity, otherwise plain text next to the icon | The icon image is swapped for one with the number drawn in | Text next to the icon |
| Tooltip | "5 need you" | "5 need you" | None |

The Linux build omits `linux-ksni` because showing the count beside the icon requires the AppIndicator backend (designer's call). This backend does not report left clicks. "Open" in the menu opens the panel at the top right of the screen because Tauri cannot read the icon's position on Linux.[^tauri-tray] [^tauri-tray-api] [Platform constraints](../architecture/platform-constraints.md) has the details. Windows swaps the icon image because it does not support text next to the icon.[^tauri-tray-api]

The tooltip shows the full count. It stays hidden when the count is zero or the app cannot fetch (designer's call).

`tools/tray-icons/render.mjs` renders the Windows images ahead of time and saves them in `src-tauri/icons/tray/`. It draws the pull request icon for zero, numbers for 1 through 99, and `99+` for larger counts. Each has a variant with the dot. The `!` image has no dot (designer's call).

# Right-click menu

| Item | Result |
|---|---|
| Open | Opens the panel |
| Refresh | Runs one sync |
| Settings | Opens the [Settings](settings.md) window |
| Quit | Quits the app |

# Guidance for GNOME

GNOME may hide tray icons unless an extension is installed. On Linux, the first-run screen in [First run and login](onboarding.md) tells the viewer what to do when the icon is missing.

[^logo-color]: User decision to match the logo background to the Download button
[^icon-design]: User decision on the app and menu bar icon
[^template-image]: User decision on the color and size of the macOS menu bar icon
[^tauri-tray]: Tauri v2, System Tray
[^tauri-tray-api]: tauri crate, TrayIcon
[^count-badge]: User decision to show new activity as a black circle behind the count on macOS
[^issue-322]: Review follow-up, issue #322
