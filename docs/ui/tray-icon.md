---
type: UI Spec
title: Tray icon
description: Icon states, how the count is shown, and the differences between operating systems.
tags: [ui, tray, platform]
generated: { by: "codex/gpt-6.3-astra", at: "2026-12-29T12:43:00Z" }
sources:
  - id: tauri-tray
    resource: https://v2.tauri.app/learn/system-tray/
    title: Tauri v2, System Tray
  - id: tauri-tray-api
    resource: https://docs.rs/tauri/latest/tauri/tray/struct.TrayIcon.html
    title: tauri crate, TrayIcon
---

The tray icon sits in the macOS menu bar, the Windows notification area, and the Linux tray. A glance at it tells the viewer whether they need to act. A click opens the [Panel](panel.md).

# States

| State | Appearance | Meaning |
|---|---|---|
| Nothing to do | The icon alone, with no number | The viewer does not need to act |
| Your turn | The icon and the badge count | That many pull requests are counted. [Attention rules](../domain/attention.md) defines the count. |
| New activity | The same, plus a small dot | An event arrived outside the muted repositories since the panel was last closed |
| Cannot fetch | The icon and `!` | The panel shows a fetch failure, or the viewer is logged out or must log in again (designer's call) |

A count above 99 is shown as `99+`. The dot clears when the panel closes.

# Form on each OS

The same content opens from whichever entry point suits the OS. The entry point differs between systems, and the panel that opens is the same.

| | macOS | Windows | Linux |
|---|---|---|---|
| Left click | Panel directly below the icon | Panel directly above the icon | Panel opens as a small window at a fixed spot, the top right of the screen |
| Right click | Menu | Menu | Menu |
| Count | Text next to the icon | The icon image is swapped for one with the number drawn in | Text next to the icon |
| Tooltip | "5 need you" | "5 need you" | None |

Linux differs because Tauri cannot read the icon's position there and does not detect clicks by default.[^tauri-tray] [^tauri-tray-api] [Platform constraints](../architecture/platform-constraints.md) has the details. Windows swaps the icon image because it does not support text next to the icon.[^tauri-tray-api]

Windows needs icon images for 0 to 99, `99+`, and `!`. The builder decides whether to draw them at run time or ship them.

# Right-click menu

| Item | Result |
|---|---|
| Open | Opens the panel |
| Refresh | Runs one sync |
| Settings | Opens the [Settings](settings.md) window |
| Quit | Quits the app |

On a Linux system where the left click cannot be detected, "Open" in this menu is the only way to reach the panel.

# Guidance for GNOME

GNOME may hide tray icons unless an extension is installed. On Linux, the first-run screen in [First run and login](onboarding.md) tells the viewer what to do when the icon is missing.

[^tauri-tray]: Tauri v2, System Tray
[^tauri-tray-api]: tauri crate, TrayIcon
