---
type: Reference
title: Platform constraints
description: What Tauri and each OS can and cannot do, as confirmed in official documentation.
tags: [architecture, tauri, platform, linux, windows, macos]
generated: { by: "codex/gpt-6.3-astra", at: "2026-12-29T16:00:32Z" }
sources:
  - id: tauri-tray
    resource: https://v2.tauri.app/learn/system-tray/
    title: Tauri v2, System Tray
  - id: tauri-tray-api
    resource: https://docs.rs/tauri/latest/tauri/tray/struct.TrayIcon.html
    title: tauri crate, TrayIcon
  - id: tauri-notification
    resource: https://v2.tauri.app/plugin/notification/
    title: Tauri v2, Notifications plugin
  - id: notify-rust
    resource: https://docs.rs/notify-rust/latest/notify_rust/
    title: notify-rust crate
  - id: wry-wkwebview
    resource: https://github.com/tauri-apps/wry/blob/wry-v0.58.2/src/wkwebview/mod.rs
    title: wry 0.58.2, WKWebView source
  - id: tauri-positioner
    resource: https://v2.tauri.app/plugin/positioner/
    title: Tauri v2, Positioner plugin
  - id: tauri-global-shortcut
    resource: https://v2.tauri.app/plugin/global-shortcut/
    title: Tauri v2, Global Shortcut plugin
  - id: tauri-autostart
    resource: https://v2.tauri.app/plugin/autostart/
    title: Tauri v2, Autostart plugin
  - id: tauri-opener
    resource: https://v2.tauri.app/plugin/opener/
    title: Tauri v2, Opener plugin
  - id: tauri-github-pipeline
    resource: https://v2.tauri.app/distribute/pipelines/github/
    title: Tauri v2, GitHub pipeline
---

This document records the OS and Tauri constraints that shape screen behavior, as far as official documentation confirms them. The pages were read on 2026-12-29. Where a page was silent, the table says "not stated". [Open questions](../product/open-questions.md) collects what still needs confirming.

# Tray icon

| Capability | macOS | Windows | Linux |
|---|---|---|---|
| Detect a click | Yes | Yes | No by default. With the `linux-ksni` feature, left and middle clicks only.[^tauri-tray] |
| Read the icon's position | Yes | Yes | No. It always returns nothing.[^tauri-tray-api] |
| Text next to the icon | Yes | No[^tauri-tray-api] | Shown when an icon is also set[^tauri-tray-api] |
| Tooltip | Yes | Yes | No by default. Needs the `linux-ksni` feature.[^tauri-tray-api] |
| Right-click menu | Yes | Yes | Yes[^tauri-tray] |

This table is the basis for the per-OS forms in [Tray icon](../ui/tray-icon.md).

A Linux build needs tray libraries. Tauri's sample workflow installs `libwebkit2gtk-4.1-dev`, `libappindicator3-dev`, `librsvg2-dev`, `patchelf`, and `xdg-utils`.[^tauri-github-pipeline]

# Panel window

Windows uses Tauri's positioner plugin to place the panel above the tray icon.[^tauri-positioner] On macOS, the app converts the icon and display bounds to points to position the panel below the icon. On Linux, the panel opens at the top right of the work area because the tray provides no icon position.[^tauri-tray-api]

The panel window is transparent so the panel can have rounded corners. On macOS, the webview library wry enables transparency through a private webview API, the `drawsBackground` key.[^wry-wkwebview] As a result, the app cannot be distributed through the Mac App Store (designer's call). The panel surface stays solid until background blur is added (designer's call).

# Notifications

| Item | What was confirmed |
|---|---|
| Click detection in Tauri's notification plugin | Not stated for desktop. The page marks the actions API as mobile only.[^tauri-notification] |
| Display on Windows | Works correctly only for an installed app. During development a different name and icon appear.[^tauri-notification] |
| Click detection in another library, notify-rust | Its platform table marks waiting for an action as supported on Linux, macOS, and Windows. Defining an action is supported on Linux, limited on macOS depending on the backend, and unmarked for Windows.[^notify-rust] |

Opening a target from a notification click will probably need a library other than the official plugin. Whether it works has to be tried on each OS. The notifier port in [Layers](layers.md) hides which library is used.

# Other capabilities

| Capability | What was confirmed |
|---|---|
| Global shortcut | The platform table lists macOS, Windows, and Linux. Wayland is not stated.[^tauri-global-shortcut] |
| Launch at login | The platform table lists macOS, Windows, and Linux. The mechanism is not stated.[^tauri-autostart] |
| Opening a URL in the default browser | A plugin exists for it, and a permission can limit which URLs it opens.[^tauri-opener] |

The permission for opening URLs is limited to https URLs on the account's host.

[^tauri-tray]: Tauri v2, System Tray
[^tauri-tray-api]: tauri crate, TrayIcon
[^tauri-notification]: Tauri v2, Notifications plugin
[^notify-rust]: notify-rust crate
[^wry-wkwebview]: wry 0.58.2, WKWebView source
[^tauri-positioner]: Tauri v2, Positioner plugin
[^tauri-global-shortcut]: Tauri v2, Global Shortcut plugin
[^tauri-autostart]: Tauri v2, Autostart plugin
[^tauri-opener]: Tauri v2, Opener plugin
[^tauri-github-pipeline]: Tauri v2, GitHub pipeline
