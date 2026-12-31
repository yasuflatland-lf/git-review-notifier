---
type: Domain Rule
title: Activity events
description: Rules that derive the events behind notifications from the difference between two snapshots.
tags: [domain, events, diff]
generated: { by: "codex/gpt-6.3-astra", at: "2026-12-31T08:35:10Z" }
sources:
  - id: review-summaries
    resource: Design session with the user (2026-12-31)
    title: User decisions on review summaries, change requests and the viewer's latest push
  - id: issue-324
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/324
    title: Derive merge and close events and their notifications
  - id: merge-notifications
    resource: Design session with the user (2026-12-31)
    title: User decisions on merge notifications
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

Event derivation compares the previous and current snapshots, including each pull request's `Attention` and `MergeReadiness`. It also takes a list of departures, each with a merge or close outcome.[^issue-324] [Notifications](../ui/notifications.md) defines how events become notification text.

A missing pull request alone tells the app nothing about the outcome. [Sync strategy](../architecture/sync-strategy.md) explains how the app compares snapshots.

# Kinds of event

| Event | Derived when | Actor | Open target |
|---|---|---|---|
| Review requested | The pull request is in "Review" now and was not before | The pull request author | The pull request |
| Replied | Another human left a comment, including a review summary, on the viewer's pull request and its identifier was absent from the previous snapshot's seen comments.[^review-summaries] | The commenter | That person's oldest new comment or review summary |
| Replied | A pull request in "Review follow-up" has a [waiting reply](attention.md#review-follow-up) whose identifier was absent from the list of seen comments for that pull request in the previous snapshot.[^issue-322] | The commenter | That person's oldest new reply |
| Changes requested | The viewer's pull request has a change-request review that was absent before | The reviewer | That review |
| Approved | The viewer's pull request has an approving review that was absent before | The reviewer | The pull request |
| Merged | A pull request from the previous snapshot was merged. The viewer wrote it or it was in "Review" or "Review follow-up". The viewer's own pull requests qualify even without a row.[^merge-notifications] | Whoever merged it, if known | The pull request |
| Closed | Someone closed the viewer's pull request from the previous snapshot without merging it (designer's call). | Whoever closed it, if known | The pull request |
| Became mergeable | The pull request was and is in "Approved", and its [Merge readiness](merge-readiness.md) went from blocked or waiting to ready | None | The pull request |
| Became blocked | The viewer's pull request gains a kind of blocker while it stays in "Approved" or while it has no standing approval.[^issue-321] | None | The open target of that blocker |

A departure leaves no row in the panel.[^merge-notifications] The event uses the title and target from the previous snapshot and the current sync time.[^issue-324] A merge on someone else's pull request also carries the author's name. A merge stays silent for "Team request" (designer's call) and for another person's pull request with no row, including one the viewer already approved.[^merge-notifications] Closing someone else's pull request without merging it also stays silent (designer's call).

A bot's merge or close counts whether or not the viewer switched the bot on. An unknown actor also counts, so an automatic merge can trigger a notification (designer's call).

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

Comments and reviews are recognized as new by the identifier GitHub gives them. Comparing timestamps alone drops or repeats items at the edge of a fetch. Each pull request in a snapshot holds the identifiers of the comments and reviews already seen. Editing a review summary leaves its identifier unchanged, so the edit triggers no new event (designer's call).

# New activity

Departures get no activity time because they leave no row.[^issue-324] When a sync derives an event for an open pull request, it records the sync time on that pull request in the tracked pull requests aggregate (designer's call). A row has new activity when that time is later than the time the panel was last closed. Before the viewer first closes the panel, any pull request with a recorded event has new activity (designer's call). The time is saved with the snapshot, so the mark survives a restart, and it is recorded even when the events are folded into an absence summary.

Events in a muted repository are derived like any other, so any remaining row still shows new activity. [Notifications](../ui/notifications.md) drops them before anything is sent.

# Absence

In either of these cases the function summarizes activity on open pull requests. It returns merge and close events separately, even when the summary count is zero (designer's call). The sync times described under "New activity" are returned alongside it, muted repositories included.

- There is no previous snapshot (the first sync).
- The previous sync was five or more minutes ago (right after launch, wake, or a network recovery).

The absence summary carries the number of events on open pull requests outside muted repositories. The first sync cannot derive events, so it uses the number of counted pull requests. When the count is zero, the function omits the summary but still returns any recorded sync times.

Snapshots are saved to disk so that the comparison still works after a restart. [Layers](../architecture/layers.md) lists the port that stores them.

[^design-session]: User decisions from the design session
[^issue-321]: Blockers before approval, issue #321
[^issue-322]: Review follow-up, issue #322
[^issue-324]: Merge and close notifications, issue #324
[^merge-notifications]: User decisions on merge notifications
[^review-summaries]: User decisions on review summaries, change requests and the viewer's latest push, 2026-12-31
