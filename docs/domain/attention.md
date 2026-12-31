---
type: Domain Rule
title: Attention rules
description: Rules that place a pull request in a category and decide whether it is counted.
tags: [domain, attention, badge]
generated: { by: "codex/gpt-6.3-astra", at: "2026-12-31T07:49:25Z" }
sources:
  - id: review-summaries
    resource: Design session with the user (2026-12-31)
    title: User decisions on review summaries
  - id: issue-321
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/321
    title: Show failed checks and conflicts on the viewer's pull requests before approval
  - id: gh-search
    resource: https://docs.github.com/en/search-github/searching-on-github/searching-issues-and-pull-requests
    title: Searching issues and pull requests
  - id: design-session
    resource: Design session with the user (2026-12-29)
    title: User decisions from the design session
  - id: issue-322
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/322
    title: "Review follow-up, issue #322"
  - id: review-follow-up
    resource: Design session with the user (2026-12-31)
    title: User decisions on review follow-up
---

The attention rules take one pull request snapshot, the viewer, the known bots, the muted repositories, and the merge readiness, and return the category the pull request belongs to and whether it is counted. They are implemented as a function with no input or output. The [Glossary](../product/glossary.md) defines the terms.

State comes from GitHub. The app has no "mark as read" action.[^design-session] At the next sync, the app checks whether the pull request still needs attention.

# Category conditions

A pull request belongs to at most one category. Check the rows from the top and use the first that matches. A pull request that matches none is not shown.

| Order | Category | Applies to | Condition | Counted |
|---|---|---|---|---|
| 1 | Reply or fix | The viewer's pull requests | It has unanswered activity | Yes |
| 2 | Approved | The viewer's pull requests | It has one or more standing approvals | Yes when [Merge readiness](merge-readiness.md) is ready or blocked. No when it is waiting. |
| 3 | Reply or fix | The viewer's pull requests | It is not a draft and has a [blocker before approval](merge-readiness.md#blockers-before-approval).[^issue-321] | Yes |
| 4 | Review | Other people's pull requests | The viewer is named in the review requests | Yes |
| 5 | Review follow-up | Other people's pull requests | A reply awaits the viewer in a review thread they took part in | No[^review-follow-up] |
| 6 | Team request | Other people's pull requests | At least one review request remains | No |

Only open pull requests are considered. Drafts skip row 3 only.[^issue-321]

GitHub includes requests to the viewer's teams in `review-requested:@me`.[^gh-search] Row 6 applies only after the app has ruled out a personal request and a review follow-up. It needs no team membership list.

# Unanswered activity

The viewer's pull request has unanswered activity when any of these holds.

1. An unresolved review thread ends with a comment from another human, and that comment is newer than the viewer's latest push.
2. A top-level comment from another human is newer than both the viewer's latest top-level comment and the viewer's latest push.
3. A review requesting changes is newer than the viewer's latest push.

Under condition 2, a review summary counts as a top-level comment on the viewer's own pull request.[^review-summaries] Replying in every thread of the review leaves the summary unanswered. The viewer's own summary counts as their top-level comment and answers earlier top-level comments, including summaries (designer's call).

Condition 2 uses the viewer's latest top-level comment because a reply in a review thread answers only that thread (designer's call).

Under this definition, replying in a thread clears that thread's activity, and pushing a fix clears all of it. A push counts as an answer to every thread. If each fixed comment also needed a reply, the count would stay up longer than the work does.

Bot comments do not count as comments from another human. Only bots the viewer has switched on in settings are treated like humans.[^design-session] The same holds for a bot's reviews: a change request or an approval from a bot that is not switched on is ignored in every condition on this page.

A review request is different, because the request is addressed to the viewer whoever opened the pull request. A pull request opened by a bot, such as a dependency update, is in "Review" and counted when it requests the viewer's review.

# Review follow-up

A reply awaits the viewer when an unresolved thread contains a comment by the viewer and ends with a comment from another human.[^issue-322] The same bot settings apply as for unanswered activity. A personal review request takes precedence over a reply (designer's call).

If the viewer has submitted a review, only comments newer than that review qualify. An approval, a request for changes, or a comment review answers every thread whose last comment predates the review (designer's call).

# Standing approvals

A standing approval is a reviewer's latest opinion when that opinion is an approval. If a reviewer approves and later requests changes, their approval no longer stands. When a reviewer's approval and change request carry the same time, the change request is the latest (designer's call).

If any reviewer's change request is newer than the viewer's latest push, the first category applies and the pull request goes to "Reply or fix".

# Badge count

The badge counts all pull requests in the "To do" tab of the [panel](../ui/panel.md), regardless of the search query. Every other pull request with a category appears in "Watching". A pull request in a muted repository keeps its category and is never counted.[^design-session] Pull requests inside a group are counted one by one. When the count is zero, the tray icon shows no number. [Tray icon](../ui/tray-icon.md) defines the display.

# When a row disappears

| Category | What happens on GitHub | Result |
|---|---|---|
| Reply or fix | Replies, or pushes | Once no unanswered activity remains, the row moves to "Approved" if an approval stands. Otherwise it stays in "Reply or fix" while a blocker applies and disappears when none does. |
| Reply or fix | Clears the conflict or fixes the failed checks | With no unanswered activity or standing approval, the row disappears when the last blocker clears or the viewer marks the pull request as a draft. |
| Approved | Merges or closes the pull request | The row disappears. |
| Review | Submits a review | Once GitHub removes the personal request, the app checks rows 5 and 6. A new personal request brings the row back to "Review". |
| Review follow-up | The viewer replies, someone resolves the thread, or the viewer submits a later review | When no replies await the viewer, the row moves to "Team request" if a request remains. Otherwise it disappears. |
| Review follow-up | Someone merges or closes the pull request | The row disappears. |
| Team request | A team member submits a review | The row disappears once GitHub removes the request. |

[^design-session]: User decisions from the design session
[^gh-search]: Searching issues and pull requests
[^issue-321]: Blockers before approval, issue #321
[^issue-322]: Review follow-up, issue #322
[^review-follow-up]: User decisions on review follow-up
[^review-summaries]: User decisions on review summaries, 2026-12-31
