---
type: Reference
title: Platform constraints
description: What Tauri and each OS can and cannot do, as confirmed in official documentation.
tags: [architecture, tauri, platform, linux, windows, macos]
generated: { by: "codex/gpt-6.3-astra", at: "2026-12-30T04:21:55Z" }
sources:
  - id: tauri-title-bar
    resource: https://docs.rs/tauri/latest/tauri/enum.TitleBarStyle.html
    title: tauri crate, TitleBarStyle
  - id: macos-settings-test
    resource: Test on macOS 27.2.1 (2027-01-01)
    title: Test of the settings window with the overlay title bar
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
  - id: notify-rust-source
    resource: https://docs.rs/crate/notify-rust/4.19.1/source/src/
    title: notify-rust 4.19.1 source code
  - id: notification-test
    resource: https://github.com/yasuflatland-lf/git-review-notifier/pull/60
    title: Notification test on macOS 27.2.1 while implementing issue 21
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
  - id: sys-locale
    resource: https://docs.rs/sys-locale/0.3.2/sys_locale/
    title: sys-locale crate
  - id: sys-locale-unix
    resource: https://docs.rs/sys-locale/0.3.2/src/sys_locale/unix.rs.html
    title: sys-locale crate, Unix source
  - id: tauri-github-pipeline
    resource: https://v2.tauri.app/distribute/pipelines/github/
    title: Tauri v2, GitHub pipeline
---

This document records the OS and Tauri constraints that shape screen behavior, as far as official documentation, library source, or a test on a machine confirms them. The documentation pages were read on 2026-12-29. Where a page was silent, the table says "not stated". [Open questions](../product/open-questions.md) collects what still needs confirming.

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

The panel window is transparent so the panel can have rounded corners. On macOS, the webview library wry enables transparency through a private webview API, the `drawsBackground` key.[^wry-wkwebview] As a result, the app cannot be distributed through the Mac App Store (designer's call). The panel fills the window with a solid surface while it waits for the first state. Once the content arrives, the panel follows the [visual style](../ui/visual-style.md) for blur and the solid fallback.

# Notifications

| Item | What was confirmed |
|---|---|
| Click detection in Tauri's notification plugin | Not stated for desktop. The page marks the actions API as mobile only.[^tauri-notification] |
| Display on Windows | Works correctly only for an installed app. During development a different name and icon appear.[^tauri-notification] |
| Click detection in another library, notify-rust | Its platform table marks waiting for an action as supported on Linux, macOS, and Windows. Defining an action is supported on Linux, limited on macOS depending on the backend, and unmarked for Windows.[^notify-rust] |

The notifier adapter uses notify-rust. The notifier port in [Layers](layers.md) hides which library is used.

## macOS

| Item | notify-rust 4.19.1 source only[^notify-rust-source] |
|---|---|
| Click | The library uses `NSUserNotificationCenter` through `mac-notification-sys` and can wait for a click on the notification body. |
| Image | The image appears on the right of the banner. It cannot replace the app icon. |

Only macOS 27.2.1 was tested. Notification Center accepted notifications with all four icon kinds from a development build posting as `com.apple.Terminal`. Terminal lacked permission to send notifications, so macOS asked for permission instead of showing a banner. Banner appearance, the notification image and click delivery were not observed.[^notification-test]

## Windows

| Item | notify-rust 4.19.1 source only[^notify-rust-source] |
|---|---|
| Click | The library reports toast activation while it waits. It stops waiting when the toast is dismissed or times out. |
| Image | The library places the image below the toast text, not in the app icon position. The placement comes from its toast backend, the `tauri-winrt-notification` 0.8.1 source. |
| Identity | An installed app passes its app identifier. A development build uses the library's default identity. |

## Linux (XDG)

| Item | notify-rust 4.19.1 source only[^notify-rust-source] |
|---|---|
| Click | The library reports a click on the notification body only if the notification has a `default` action. |
| Image | The library passes the notification image in the `image-path` hint. The app also sets the app icon to the executable name as a fallback for servers that ignore `image-path`. |
| Body | The library sends the body to the server unchanged. When the server reports the `body-markup` capability, the app escapes `&`, `<` and `>` in the body. |

# Other capabilities

| Capability | What was confirmed |
|---|---|
| Page drawn under the title bar | Tauri offers the overlay title bar on macOS only. The page must mark the areas that drag the window. Tauri documents that such a window cannot be dragged while it is in the background, and that the height of the title bar differs between macOS versions.[^tauri-title-bar] A double-click on a marked area zoomed the window and a second one restored it, tried with simulated pointer events. Dragging with a real pointer is untried. In full screen, macOS shows its title bar over the top of the page while the pointer is at the top edge.[^macos-settings-test] |
| Global shortcut | The platform table lists macOS, Windows, and Linux. Wayland is not stated.[^tauri-global-shortcut] |
| Launch at login | The platform table lists macOS, Windows, and Linux. The mechanism is not stated.[^tauri-autostart] |
| Opening a URL in the default browser | A plugin exists for it, and a permission can limit which URLs it opens.[^tauri-opener] |
| OS language preferences | The app uses the `sys-locale` crate to read preferred languages in order on macOS, Windows, and Linux.[^sys-locale] On Linux, the crate checks the `LANGUAGE`, `LC_ALL`, `LC_MESSAGES`, and `LANG` environment variables in that order.[^sys-locale-unix] |

On macOS the settings window may also drag and zoom itself. No other window or OS has that permission (designer's call).

The screens have no permission to open URLs (designer's call). Rust opens a URL through the plugin only after [`OpenTarget`](../domain/value-objects.md) accepts it.

[^tauri-title-bar]: tauri crate, TitleBarStyle
[^macos-settings-test]: Test of the settings window with the overlay title bar
[^tauri-tray]: Tauri v2, System Tray
[^tauri-tray-api]: tauri crate, TrayIcon
[^tauri-notification]: Tauri v2, Notifications plugin
[^notify-rust]: notify-rust crate
[^wry-wkwebview]: wry 0.58.2, WKWebView source
[^notify-rust-source]: notify-rust 4.19.1 source code
[^notification-test]: Notification test on macOS 27.2.1 while implementing issue 21
[^tauri-positioner]: Tauri v2, Positioner plugin
[^tauri-global-shortcut]: Tauri v2, Global Shortcut plugin
[^tauri-autostart]: Tauri v2, Autostart plugin
[^tauri-opener]: Tauri v2, Opener plugin
[^sys-locale]: sys-locale crate
[^sys-locale-unix]: sys-locale crate, Unix source
[^tauri-github-pipeline]: Tauri v2, GitHub pipeline
