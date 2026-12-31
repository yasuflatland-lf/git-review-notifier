---
type: Product Brief
title: Overview
description: What the app is, who it is for, and why it exists, with its goals, non-goals, and failure modes to avoid.
tags: [product, goals]
generated: { by: "codex/gpt-6.3-astra", at: "2026-12-31T02:41:19Z" }
sources:
  - id: issue-338
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/338
    title: Switch the update check on
  - id: design-session
    resource: Design session with the user (2026-12-29)
    title: User decisions from the design session
  - id: license-decision
    resource: Session with the user (2026-12-30)
    title: User decision on the license
---

git-review-notifier is a desktop app that sits in the tray on macOS, Windows, and Linux and tells a GitHub user which pull requests need their action next. The name is the repository name; the product name is undecided. The app covers two kinds of activity: review requests sent to the user, and replies, change requests, and approvals on the user's own pull requests.

Today the user opens the GitHub site to check on things. That habit misses two moments: when a comment lands on their pull request, and when the pull request becomes ready to merge.[^design-session] The app reports both.

# Goals

1. The user learns about review requests addressed to them, and about replies, change requests, and approvals on their own pull requests, without opening the site.
2. The number on the tray icon is the count of pull requests where the user acts next. When no number shows, the user has nothing to do. [Attention rules](../domain/attention.md) define the count.
3. Clicking a pull request notification or a row opens the matching comment or check result in the browser.
4. When an approved pull request cannot be merged, the app shows why (a conflict, failed checks, and so on). [Merge readiness](../domain/merge-readiness.md) defines the reasons.
5. The display centers on who did what to the user. A row is one pull request, and people and their actions are listed inside it.
6. Pull requests with numbered titles such as `PLA-482 1/3` are grouped by patterns the user registers. [Grouping](../domain/grouping.md) defines the rules.
7. The app runs on macOS, Windows, and Linux.
8. The [update notice](../architecture/update-check.md) includes one notification per new version and a banner in the panel. Both open the release page.[^issue-338]

# Non-goals

The first version leaves out the items below. Where the design keeps room for a later addition, [Layers](../architecture/layers.md) lists the extension point.

| Item | Handling |
|---|---|
| GitHub Enterprise | Not built. An extension point exists. |
| Multiple accounts | Not built. An extension point exists. |
| Regular-expression patterns | Not built. An extension point exists. |
| Replying, approving, or merging inside the app | Not built. The user does these in the browser. |
| Replies and mentions addressed to the user on other people's pull requests | Not built. |
| Issues and Discussions | Not built. |
| Read and unread tracking | Not built. State comes from GitHub. |
| App-specific quiet hours | Not built. The app follows the OS setting. |
| Installing updates, code signing, notarization | Not built. The app tells the viewer when a newer version exists and opens its release page. |

# Failure modes to avoid

The app has failed if any of these happen, even when every feature works.

- Notifications arrive so often that the user turns them off.
- Requests the user will never act on fill the count, so it never reaches zero.
- The chore of visiting the site is replaced by the chore of marking things read in the app.
- The app looks like a different product on each OS.

# How it is built

The app fetches pull request state on a timer and compares it with the previous fetch. [Sync strategy](../architecture/sync-strategy.md) records the alternatives and the reasons.

# License

The repository is under the MIT License, and `LICENSE` at its root holds the text.[^license-decision]

[^design-session]: User decisions from the design session
[^license-decision]: User decision on the license
[^issue-338]: Switch the update check on, issue #338
