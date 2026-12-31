---
type: Architecture
title: Update check
description: How the app checks for a newer stable version and remembers which version it announced.
tags: [architecture, updates, notifications]
status: draft
generated: { by: "codex/gpt-6.3-astra", at: "2026-12-31T02:24:34Z" }
sources:
  - id: design-session
    resource: Design session with the user (2026-12-31)
    title: User decisions from the design session
  - id: issue-332
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/332
    title: Add the domain types, ports and panel state field for the update notice
  - id: issue-334
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/334
    title: Read the latest version from the site
  - id: issue-335
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/335
    title: Store the update notice state in a file
  - id: issue-336
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/336
    title: Add the update check procedure and its schedule
  - id: issue-338
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/338
    title: Switch the update check on
---

The update check is not running until #338 ([9/9]) is merged.[^issue-338]

Once a day the app checks a file on the project site for a newer stable version. It sends one OS notification per version and keeps an update banner in the panel until the viewer runs the newer version. Both open that version's release page on github.com. The app never downloads or installs an update.[^design-session]

# What counts as a newer version

An `AppVersion` has three decimal numbers in major, minor, patch order. Each fits in a `u64`. Only zero itself can start with zero. Dots separate the numbers. The app accepts `0.3.0` and rejects prefixes, suffixes, spaces and missing parts. It compares the numbers in order, so `0.9.9 < 0.10.0 < 1.0.0`.[^issue-332]

The banner appears only when the last successful check found a version higher than the running version. Without a running version there is no banner or notification. Rust builds the release page in `release_page` using the fixed path `https://github.com/yasuflatland-lf/git-review-notifier/releases/tag/v<version>`. The screen receives the version text and URL together. It never compares versions or opens a URL supplied by the site.[^issue-332]

# Request

`LatestVersionSource` sends one GET to `https://yasuflatland-lf.github.io/git-review-notifier/latest.json` with `User-Agent: git-review-notifier` and a 10-second timeout. The shared HTTP client refuses redirects. The adapter has no access to the viewer's token and sends no `Authorization` header, cookie or query string. It never logs the response body.[^issue-334]

| Response | Result |
|---|---|
| 200 with `{"format":1,"version":"0.3.0"}` | `Ok` with version `0.3.0` |
| 200 with extra keys | Ignore the extra keys and accept an otherwise valid response |
| 200 with a missing `format` or any value other than the JSON integer `1`, including `"1"` and `1.0` | `Invalid` |
| 200 with a missing `version`, a non-string value or a string that `AppVersion::parse` rejects | `Invalid` |
| 200 with invalid JSON | `Invalid` |
| Body longer than 1024 bytes | Stop reading as soon as the limit is exceeded and return `Invalid` |
| Any other status, including a redirect | `Unavailable` |
| Connection failure or timeout, including while reading the body | `Offline` or `Unavailable`, as determined by `http_failure::classify` |

# Remembered state

`UpdateStore` keeps `update.json` in the app data directory alongside the snapshots. The file belongs to the installation. Neither its name nor its contents identify an account. Logging out leaves the running version and update state intact.[^issue-332] [^issue-335]

```json
{ "version": 1, "data": { "latest": "0.3.0", "announced": "0.2.1" } }
```

Each value in `data` is an `AppVersion` in display form or `null`. Saving replaces the file. A missing file gives `Ok(None)`. For an unknown file version, broken JSON or an invalid app version, the store logs a warning and treats the file as missing without keeping a copy. Losing the file can cause a repeated notification.[^issue-335]

After a successful check, the app replaces `latest` even if the version went down. It saves the state, redraws the panel to show or remove the banner, then decides whether to announce the update.[^issue-336]

The app announces an available version only when someone is logged in and `announced` is absent or lower. If nobody is logged in, the decision waits until login. The app sends the [notification](../ui/notifications.md) in the current locale, sets `announced` to the version it sent and saves again. It counts the notification as sent even if the OS hides it. A failed save at either step logs a warning and the app continues with the state in memory.[^issue-336]

# Schedule

The first check is due 10 seconds after startup. From the time a check finishes, the app waits 24 hours after success or 1 hour after failure. Checks never overlap.[^issue-336]

An offline tick never starts a check or changes the due time. A check starts on the first online tick at or after the due time, even if the computer slept through it. If the clock moves back, an online tick starts a check early only when the due time is more than 24 hours away.[^issue-336]

The check runs independently of login and [sync](sync-strategy.md). The app holds no session lock during the request. A failed check logs a warning, leaves the remembered state alone and sends nothing to the screen. The viewer sees no error, and neither the tray icon nor sync changes.[^issue-336]

[^design-session]: User decisions from the design session
[^issue-332]: Update notice rules, issue #332
[^issue-334]: Latest version request, issue #334
[^issue-335]: Update state file, issue #335
[^issue-336]: Update check and schedule, issue #336
[^issue-338]: Switch the update check on, issue #338
