---
type: Open Questions
title: Open questions
description: Facts to confirm at the start of implementation and decisions not yet made.
tags: [product, risk]
generated: { by: "codex/gpt-6.3-astra", at: "2027-01-01T00:55:09Z" }
sources:
  - id: panel-first-look
    resource: Design session with the user (2027-01-01)
    title: User decisions on the panel's first look
  - id: macos-settings
    resource: Design session with the user (2027-01-01)
    title: User decision on the macOS look of the settings window
  - id: gh-oauth-authorizing
    resource: https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps
    title: GitHub Docs, Authorizing OAuth apps
  - id: gh-app-refresh
    resource: https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/refreshing-user-access-tokens
    title: GitHub Docs, Refreshing user access tokens
  - id: sonar-project-analysis
    resource: SonarQube Cloud API and organization page (2026-12-30)
    title: Pull request quality gate results and organization plan
  - id: sonar-automatic-analysis
    resource: https://docs.sonarsource.com/sonarqube-cloud/analyzing-source-code/automatic-analysis.md
    title: SonarQube Cloud documentation, Automatic analysis
  - id: sonar-subscription-plans
    resource: https://docs.sonarsource.com/sonarqube-cloud/administering-sonarcloud/managing-subscription/subscription-plans.md
    title: SonarQube Cloud documentation, Subscription plans
---

This document lists what the specification states without confirmation and what nobody has decided yet. When an item is settled, write the result into the document it belongs to and delete the row here.

# Confirm with a prototype first

| Item | Why it needs confirming | If it cannot be done |
|---|---|---|
| Wake and network return | The clock and route checks in [Sync strategy](../architecture/sync-strategy.md#triggers) have not been tried on macOS, Windows or Linux. | The next scheduled sync or a manual refresh picks up changes. |
| Detecting a click on a notification, per OS | Tauri's notification plugin does not document click detection on desktop. See [Platform constraints](../architecture/platform-constraints.md). | On that OS a notification only informs. The viewer opens things from the panel. Record this in [Notifications](../ui/notifications.md). |
| Opening the search field by typing with an input method | Composition has to start while the field is still closed. How each OS webview handles that is untested. | The viewer opens the field with the search button or the shortcut before typing. |
| A notification icon that differs by kind (green for approved and mergeable, the reply arrow for a reply), per OS | It is not confirmed that each OS lets one notification carry its own icon. | On that OS the notification keeps the app icon, and its text alone says the pull request can merge. |
| Global shortcuts under Wayland | The documentation says nothing about Wayland. | Where the shortcut does not work, the settings screen says so under the shortcut field. |
| Moving the macOS settings window while it is in the background | Tauri documents that a window with this title bar cannot be dragged then. Nobody has tried it in this app. See [Platform constraints](../architecture/platform-constraints.md). | The viewer clicks the window first, then drags it. |
| The OS title bar of the settings window on Windows and Linux | The sidebar below the OS title bar has not been seen in a running app on either OS. | Record the difference in [Visual style](../ui/visual-style.md) and open an issue. |
| The app's own origin | It is unverified whether `'self'` in the [screen policy](../architecture/layers.md#what-the-screens-may-load-and-call) covers `tauri://localhost` on macOS and Linux and `http://tauri.localhost` on Windows. | The webview may block the bundled script or stylesheet. If the panel stays empty, check the origin first. |
| The `ipc:` scheme in WebKitGTK | It is unverified whether WebKitGTK accepts `ipc:` in `connect-src` on Linux. | Tauri is expected to log a warning and fall back to its message channel so the screens keep working. |
| GitHub avatar host | It is unverified whether GitHub serves all avatars from `https://avatars.githubusercontent.com`, including those of enterprise managed users. | The policy blocks avatars from other hosts, such as `private-avatars.githubusercontent.com`. The row shows initials instead. |

# Confirm in official documentation during implementation

| Item | Current state |
|---|---|
| OAuth endpoints on GitHub Enterprise | Unconfirmed. Out of scope for the first version; confirm when support is added. |
| Whether GitHub returns an empty `scope` when an OAuth app renews an expiring token | Unconfirmed; no renewal has been tried against GitHub. The OAuth app documentation says the new token has the same scopes as the previous one, and its example response lists them. It does not say whether `scope` can be empty.[^gh-oauth-authorizing] For GitHub Apps, `scope` is always an empty string.[^gh-app-refresh] The app [keeps the stored scope](../architecture/github-integration.md#token-expiry) when the response reports none, so nothing depends on the answer. |
| Whether a team's name can be read with the `repo` scope alone | Unconfirmed. The first version does not read team data, so nothing depends on the answer. |
| Which commit fields GitHub returns when someone other than the pull request author chooses "Update branch" with rebase | Inferred from the [single-account checks](../architecture/github-integration.md#observed-github-behavior). Each rewritten commit is expected to keep the pull request author as author, list the other person as committer, have one parent and have `committedViaWeb: false`. |
| Which account GitHub records as author when someone other than the suggestion's writer presses "Commit suggestion" | Not tried. The same account wrote and committed the suggestion. |
| Whether a summary-only review from someone other than the pull request author changes `updatedAt` and leaves `totalCommentsCount` unchanged | Not tried. The pull request author submitted both reviews. |
| Whether and when `totalCommentsCount` counts a review summary | Inferred from the [single-account checks](../architecture/github-integration.md#observed-github-behavior). The count stayed unchanged through reads about 130 and 300 seconds after the two summary-only reviews. After a line comment followed each one, the count read one higher than the number of issue and review comments, so GitHub appears to count the summary later (inferred). |
| Whether the Sonar way coverage condition fails a pull request with 20 or more new lines | Unconfirmed. The gate results for the two pull requests analyzed so far listed no coverage or duplication condition.[^sonar-project-analysis] Automatic Analysis does not support coverage.[^sonar-automatic-analysis] If the coverage condition fails, removing it requires a custom quality gate. The organization uses the Free plan.[^sonar-project-analysis] Only the Team and Enterprise plans list custom quality gates.[^sonar-subscription-plans] Check the quality gate result for the first pull request with 20 or more new lines. See [Code quality](../engineering/ci.md#code-quality). |

# Not yet decided

| Item | Current placeholder |
|---|---|
| What the settings window shows when nobody is logged in | After "Log out", the window still shows the previous account and its controls. If the app cannot read the settings at all, the window stays empty. |
| How the viewer reaches the login code after choosing "Log in again with a different permission" | The panel opens and shows the code. |
| For each OS, whether the shortcut follows the key's position or the character printed on it | The app records the key by position. On Windows and Linux with a non-US layout, the registered key may differ from the one pressed (unconfirmed). |
| Whether "Refresh", waking from sleep, and the network returning start a sync while the app waits for a rate limit to reset | [Sync strategy](../architecture/sync-strategy.md) says these triggers start a sync at once. It also says the app waits until the reported reset time. The code starts a sync for all three. Only opening the panel waits. |
| How to handle differences in plural selection between readers | For Lithuanian at 22, Rust's `intl_pluralrules` 7.0.2 selects `other` and TypeScript's `Intl.PluralRules` selects `few`. English and Japanese are unaffected. When [adding a language](../ui/languages.md#adding-a-language), compare the plural categories both readers select for a sample of counts (designer's call). |
| Product name | The repository name `git-review-notifier` stands in. The name becomes the bundle identifier, so decide before the first release. |
| Source and license of the notification icons | The user supplied `reply.svg` and `check-circle.svg` in `docs/ui/assets/`. Confirm where they come from and their license before the first release. |
| Code signing and notarization | Not done in the first version. The Tauri documentation says Windows notifications show the correct name only for an installed app. |
| The OAuth app registered on GitHub | The user registers it and passes its client ID as build-time configuration. The device flow must be enabled in the app's settings. |
| How a security fix reaches a package that appears only in a lock file | Renovate proposes none. See [Dependency updates](../engineering/dependency-updates.md). |
| How a disabled control other than a button looks | The parts show only a not-allowed cursor. [Shared components](../ui/components.md#behavior-of-the-controls) covers buttons. |
| Text contrast | Which colors should settings use to meet the [4.5 to 1 minimum](../ui/components.md#accessibility)? The panel passes with its pale blue selection.[^panel-first-look] In dark settings, secondary text on a search highlight over a gray result row measures 4.496390 to 1 in `src/tokens/theme.test.ts`.[^macos-settings] Check the earlier reports about slot chips on selected patterns in both appearances and about chips and preview matches on light cards against the current design. |

[^panel-first-look]: User decisions on the panel's first look
[^macos-settings]: User decision on the macOS look of the settings window
[^gh-oauth-authorizing]: GitHub Docs, Authorizing OAuth apps
[^gh-app-refresh]: GitHub Docs, Refreshing user access tokens
[^sonar-project-analysis]: Pull request quality gate results and organization plan
[^sonar-automatic-analysis]: SonarQube Cloud documentation, Automatic analysis
[^sonar-subscription-plans]: SonarQube Cloud documentation, Subscription plans
