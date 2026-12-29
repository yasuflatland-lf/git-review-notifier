---
type: Open Questions
title: Open questions
description: Facts to confirm at the start of implementation and decisions not yet made.
tags: [product, risk]
generated: { by: "codex/gpt-6.3-astra", at: "2026-12-30T00:00:00Z" }
---

This document lists what the specification states without confirmation and what nobody has decided yet. When an item is settled, write the result into the document it belongs to and delete the row here.

# Confirm with a prototype first

| Item | Why it needs confirming | If it cannot be done |
|---|---|---|
| Detecting a click on a notification, per OS | Tauri's notification plugin does not document click detection on desktop. See [Platform constraints](../architecture/platform-constraints.md). | On that OS a notification only informs. The viewer opens things from the panel. Record this in [Notifications](../ui/notifications.md). |
| Detecting a left click on the tray icon on Linux | The documentation says it works only with the `linux-ksni` feature. | On Linux the viewer opens the panel from the right-click menu. |
| Opening the search field by typing with an input method | Composition has to start while the field is still closed. How each OS webview handles that is untested. | The viewer opens the field with the search button or the shortcut before typing. |
| A notification icon that differs by kind (green for approved and mergeable, the reply arrow for a reply), per OS | It is not confirmed that each OS lets one notification carry its own icon. | On that OS the notification keeps the app icon, and its text alone says the pull request can merge. |
| Global shortcuts under Wayland | The documentation says nothing about Wayland. | Where the shortcut does not work, the settings screen says so under the shortcut field. |

# Confirm in official documentation during implementation

| Item | Current state |
|---|---|
| Exact meaning of the search qualifiers `review-requested:@me`, `author:@me`, and `archived:false` | Unconfirmed. The official search page could not be fetched. The design tells personal requests from team requests by the type of the requested reviewer, so it does not depend on a qualifier for that. |
| The full list of values for the check rollup state (success, failure, pending, and so on) | Unconfirmed. [Merge readiness](../domain/merge-readiness.md) uses descriptive names for now. |
| OAuth endpoints on GitHub Enterprise | Unconfirmed. Out of scope for the first version; confirm when support is added. |
| Whether a team's name can be read with the `repo` scope alone | Unconfirmed. The first version does not read team data. The first version does not read team data, so nothing depends on the answer. |
| Renovate option names | Unconfirmed. [Dependency updates](../engineering/dependency-updates.md) states the intent only. |
| How Tauri reports the OS's preferred languages | Unconfirmed. [Languages](../ui/languages.md) needs the ordered list to resolve "Match system". |

# Not yet decided

| Item | Current placeholder |
|---|---|
| What the settings window shows when nobody is logged in | After "Log out", the window still shows the previous account and its controls. If the app cannot read the settings at all, the window stays empty. |
| How the viewer clears the shortcut | Once the viewer sets a shortcut, there is no way to clear it. |
| How the viewer reaches the login code after choosing "Log in again with a different permission" | The panel shows the code. The settings window does not open the panel. |
| For each OS, whether the shortcut follows the key's position or the character printed on it | The app records the key by position. On Windows and Linux with a non-US layout, the registered key may differ from the one pressed (unconfirmed). |
| What a click opens when a notification covers several events on one pull request with no unanswered comment | [Notifications](../ui/notifications.md) names the oldest unanswered comment. It gives no fallback for cases such as two approvals. |
| What the notification says when one sync brings an approval or a reply together with "became mergeable" or "became blocked" on one pull request | [Notifications](../ui/notifications.md) calls for one notification per pull request. No `NotificationContent` case holds both events. |
| How to handle differences in plural selection between readers | For Lithuanian at 22, Rust's `intl_pluralrules` 7.0.2 selects `other` and TypeScript's `Intl.PluralRules` selects `few`. English and Japanese are unaffected. When [adding a language](../ui/languages.md#adding-a-language), compare the plural categories both readers select for a sample of counts (designer's call). |
| Product name | The repository name `git-review-notifier` stands in. The name becomes the bundle identifier, so decide before the first release. |
| License of the repository | Not chosen. The repository is public, so choose one before the first release or the first outside contribution. |
| Source and license of the notification icons | The user supplied `reply.svg` and `check-circle.svg` in `docs/ui/assets/`. Confirm where they come from and their license before the first release. |
| Code signing and notarization | Not done in the first version. The Tauri documentation says Windows notifications show the correct name only for an installed app. |
| The OAuth app registered on GitHub | The user registers it and passes its client ID as build-time configuration. The device flow must be enabled in the app's settings. |
| How a disabled control looks | The parts show only a not-allowed cursor. A disabled button takes no hover or pressed style. |
| Text contrast | The app keeps the approved mock colors. Some pairs fall below the [4.5 to 1 minimum](../ui/components.md#accessibility). These include white text on selected badges, status lines, sequence tags and count pills, secondary text on selected status lines, and text on search highlights, including those on the soft row fill. Approved badges and Ready status lines also fall short on the soft fill in light appearance. Slot chips fall short in selected pattern rows in both appearances, and slot chips and preview matches fall short in light settings cards. `src/tokens/theme.test.ts` checks the ratios for each pair. The user needs to decide whether to change the colors. |
