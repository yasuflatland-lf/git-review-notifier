---
type: Domain Rule
title: Activity events
description: Rules that derive the events behind notifications from the difference between two snapshots.
tags: [domain, events, diff]
generated: { by: "codex/gpt-6.3-astra", at: "2026-12-31T02:36:09Z" }
sources:
  - id: issue-321
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/321
    title: Show failed checks and conflicts on the viewer's pull requests before approval
  - id: design-session
    resource: Design session with the user (2026-12-29)
    title: User decisions from the design session
  - id: issue-322
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/322
    title: "Review follow-up, issue #322"
---

Event derivation takes each pull request of the previous and the current sync, with its `Attention` and `MergeReadiness`, and returns the events that happened between them. It is implemented as a function with no input or output. [Notifications](../ui/notifications.md) defines how events become notification text.

GitHub does not tell the app what happened. The app fetches state twice and compares. [Sync strategy](../architecture/sync-strategy.md) explains why.

# Kinds of event

| Event | Derived when | Actor | Open target |
|---|---|---|---|
| Review requested | The pull request is in "Review" now and was not before | The pull request author | The pull request |
| Replied | The viewer's pull request has a comment from another human that was absent before | The commenter | That person's oldest new comment |
| Replied | A pull request in "Review follow-up" has a [waiting reply](attention.md#review-follow-up) whose identifier was absent from the list of seen comments for that pull request in the previous snapshot.[^issue-322] | The commenter | That person's oldest new reply |
| Changes requested | The viewer's pull request has a change-request review that was absent before | The reviewer | That review |
| Approved | The viewer's pull request has an approving review that was absent before | The reviewer | The pull request |
| Became mergeable | The pull request was and is in "Approved", and its [Merge readiness](merge-readiness.md) went from blocked or waiting to ready | None | The pull request |
| Became blocked | The viewer's pull request gains a kind of blocker while it stays in "Approved" or while it has no standing approval.[^issue-321] | None | The open target of that blocker |

Several new comments from one person on one pull request make a single "Replied" event that carries the number of comments new in this sync. The event uses the time of the oldest of those comments (designer's call).

When a reviewer requests changes and leaves comments in the same sync, the app emits both "Changes requested" and "Replied". Both carry the number of new comments from that reviewer (designer's call).

"Changes requested" and "Approved" use the review time. "Review requested", "Became mergeable" and "Became blocked" use the current sync time (designer's call).

Without a standing approval, compare the [blockers before approval](merge-readiness.md#blockers-before-approval) in both snapshots, even when the viewer has unanswered activity. Drafts have no blockers under this rule. Marking a blocked draft ready for review triggers the event (designer's call). A pull request absent from an existing previous snapshot also counts as having had no blockers, so the app announces a conflict or failed check when it first sees that pull request (designer's call).

Each pull request gets at most one "Became blocked" event per sync. It carries the first new kind of blocker in [table order](merge-readiness.md#blockers). A different list of failed checks counts as the same kind (designer's call). Once a sync sees the checks running or passing, a later failure triggers another event.

An "Approved" event carries the merge readiness at that moment, so the approval notification can add "Ready to merge" or "Checks failed".[^design-session]

# When no event is emitted

| Case | Reason |
|---|---|
| The actor is the viewer | The viewer does not need to hear about their own action. |
| A comment or review comes from a bot the viewer has not switched on | Bot activity is left out by default.[^design-session] A review request on a bot's pull request is still announced, because it adds to the count. |
| A pull request in "Review follow-up" was absent from the previous snapshot | The app cannot tell which replies are new.[^issue-322] |
| The pull request entered "Team request" | Team requests stay silent.[^design-session] |
| There is no previous snapshot | Nothing to compare with. See "Absence" below. |

# Telling new from old

Comments and reviews are recognized as new by the identifier GitHub gives them. Comparing timestamps alone drops or repeats items at the edge of a fetch. Each pull request in a snapshot holds the identifiers of the comments and reviews already seen.

# New activity

When a sync derives an event for a pull request, it records the sync time on that pull request in the tracked pull requests aggregate (designer's call). A row has new activity when that time is later than the time the panel was last closed. Before the viewer first closes the panel, any pull request with a recorded event has new activity (designer's call). The time is saved with the snapshot, so the mark survives a restart, and it is recorded even when the events are folded into an absence summary.

Events in a muted repository are derived like any other, so the row still shows new activity. [Notifications](../ui/notifications.md) drops them before anything is sent.

# Absence

In either of these cases the function returns one absence summary in place of individual events. The sync times described under "New activity" are returned alongside it, muted repositories included.

- There is no previous snapshot (the first sync).
- The previous sync was five or more minutes ago (right after launch, wake, or a network recovery).

The absence summary carries the number of events derived outside muted repositories. The first sync cannot derive events, so it uses the number of counted pull requests. When the count is zero, the function omits the summary but still returns any recorded sync times.

Snapshots are saved to disk so that the comparison still works after a restart. [Layers](../architecture/layers.md) lists the port that stores them.

[^design-session]: User decisions from the design session
[^issue-321]: Blockers before approval, issue #321
[^issue-322]: Review follow-up, issue #322
