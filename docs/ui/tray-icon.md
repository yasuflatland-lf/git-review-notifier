---
type: UI Spec
title: Tray icon
description: Icon states, how the count is shown, and the differences between operating systems.
tags: [ui, tray, platform]
generated: { by: "codex/gpt-6.3-astra", at: "2026-12-30T08:27:18Z" }
sources:
  - id: fixed-colors
    resource: Session with the user (2026-12-30)
    title: User decision to keep the macOS menu bar colors fixed
  - id: icon-design
    resource: Session with the user (2026-12-30)
    title: User decision on the app and menu bar icon
  - id: tauri-tray
    resource: https://v2.tauri.app/learn/system-tray/
    title: Tauri v2, System Tray
  - id: tauri-tray-api
    resource: https://docs.rs/tauri/latest/tauri/tray/struct.TrayIcon.html
    title: tauri crate, TrayIcon
---

The tray icon sits in the macOS menu bar, the Windows notification area, and the Linux tray. A glance at it tells the viewer whether they need to act. A left click toggles the [Panel](panel.md) on macOS and Windows.

# App icon and macOS menu bar

One drawing serves the app icon and the macOS menu bar icon. The app icon is a white bell on a dark rounded square, with a pull request mark cut out of the bell and sound waves beside it. The macOS menu bar icon is the inverse. The 18° tilt and the 89 to 55 ratio between the widths of the bell and the pull request mark are part of the drawing.[^icon-design]

The macOS menu bar uses a regular image with fixed colors, not a template image. From startup through every sync, the bell stays black on a light rounded square (`#efefef`) in both light and dark appearances. New activity adds a black dot at the upper right.[^fixed-colors]

Only [review-bell.svg](assets/review-bell.svg) is edited by hand. From this source, `tools/review-bell/render.mjs` generates [review-bell-invert.svg](assets/review-bell-invert.svg) and `tools/tray-icons/render.mjs` renders both 44 × 44 px menu bar images ahead of time.

# States

| State | Appearance | Meaning |
|---|---|---|
| Nothing to do | The icon alone, with no number | The viewer does not need to act |
| Your turn | The icon and the badge count | That many pull requests are counted. [Attention rules](../domain/attention.md) defines the count. |
| New activity | The same, plus a small dot | An event arrived outside the muted repositories since the panel was last closed |
| Cannot fetch | The icon and `!` | The panel shows a fetch failure, or the viewer is logged out or must log in again (designer's call) |

A count above 99 is shown as `99+`. The dot clears when the panel closes. When the app cannot fetch, `!` takes precedence over the count and the dot (designer's call).

# Form on each OS

The same content opens from whichever entry point suits the OS. The entry point differs between systems, and the panel that opens is the same.

| | macOS | Windows | Linux |
|---|---|---|---|
| Left click | Panel directly below the icon | Panel directly above the icon | Use "Open" in the right-click menu |
| Right click | Menu | Menu | Menu |
| Count | Text next to the icon | The icon image is swapped for one with the number drawn in | Text next to the icon |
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

[^icon-design]: User decision on the app and menu bar icon
[^fixed-colors]: User decision to keep the macOS menu bar colors fixed
[^tauri-tray]: Tauri v2, System Tray
[^tauri-tray-api]: tauri crate, TrayIcon
