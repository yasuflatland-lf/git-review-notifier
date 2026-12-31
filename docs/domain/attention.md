---
type: Domain Rule
title: Attention rules
description: Rules that place a pull request in a category and decide whether it is counted.
tags: [domain, attention, badge]
generated: { by: "codex/gpt-6", at: "2026-12-31T09:32:05Z" }
sources:
  - id: future-commit
    resource: User decision during the review of pull request 371 (2026-12-31)
    title: Keep future commit times from hiding replies after a rebase
  - id: issue-370
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/370
    title: Keep the viewer's answer when someone else rewrites their commits
  - id: issue-359
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/359
    title: Checks on GitHub behavior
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
  - id: review-summaries
    resource: Design session with the user (2026-12-31)
    title: User decisions on review summaries, change requests and the viewer's latest push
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
3. A review requesting changes is newer than both the viewer's latest top-level comment and the viewer's latest push.[^review-summaries]

A review summary counts as a top-level comment on the viewer's own pull request.[^review-summaries] The viewer's own summary answers earlier top-level comments, including other summaries, and earlier change requests (designer's call).

A reply in a review thread answers only that thread. Even replies in every thread of a review leave its summary or change request unanswered (designer's call).

When the viewer pushes a [commit that counts](#the-viewers-latest-push), it answers every thread whose last comment predates the commit. It also answers all earlier top-level comments and reviews requesting changes.[^review-summaries] If each fixed comment also needed a reply, the count would stay up longer than the work does.

Bot comments do not count as comments from another human. Only bots the viewer has switched on in settings are treated like humans.[^design-session] The same holds for a bot's reviews: a change request or an approval from a bot that is not switched on is ignored in every condition on this page.

A review request is different, because the request is addressed to the viewer whoever opened the pull request. A pull request opened by a bot, such as a dependency update, is in "Review" and counted when it requests the viewer's review.

# The viewer's latest push

On the viewer's own pull request, the app checks the last 100 commits. The viewer's latest push is the latest commit time among those that meet all three conditions below.[^review-summaries] The time stays unset if none qualify or if someone else wrote the pull request.

The viewer's latest push never moves back while the app keeps the pull request.[^issue-370] At each sync, the app keeps the later of the time it already had and the time from the current commits. A colleague who rebases or amends the viewer's commits therefore leaves earlier answers in place.

1. GitHub links the author to the viewer's account.
2. GitHub links the committer to the viewer's account, or the commit was made on GitHub's site.
3. The commit has fewer than two parents.

The app uses commit time and does not fetch push history.[^review-summaries] A clock that runs ahead can give a commit a future date and hide later replies even after a rebase.[^future-commit] The app ignores commits dated after the pull request's `updatedAt` on GitHub. It also discards a saved push time if it exceeds the `updatedAt` in the same saved entry (designer's call).

| Case | Counts as the viewer's push |
|---|---|
| The viewer commits and pushes | Yes |
| The viewer amends or rebases their commits and force-pushes | Yes, at the new commit time.[^issue-359] |
| The viewer presses "Commit suggestion" | Yes when the viewer also wrote the suggestion, as in check 4.[^issue-359] We have not tested which account GitHub records as the author when someone else wrote the suggestion. If the author is not the viewer, the commit does not count. |
| A colleague pushes their own commit | No |
| A colleague rebases the viewer's commits and force-pushes | No. The colleague is the committer. An earlier push time stays. |
| Anyone presses "Update branch" by merge | No. The commit has two parents.[^issue-359] |
| The viewer merges the base branch locally and pushes | No |
| "Update branch" by rebase, pressed by another person | No. This is inferred from check 3 in issue #359, which used one account. The account that ran the rebase was the committer and `committedViaWeb` was false.[^issue-359] |
| A bot commits, or GitHub links the author's email to no account | No |
| The viewer co-authors a commit whose author is a colleague | No. Co-authorship does not satisfy the author condition. |
| The viewer commits, a comment arrives, then the viewer pushes | Yes, at the original commit time. The later comment stays unanswered.[^review-summaries] |

## Known limits

- An amend or rebase by the viewer counts even when it changes no content.
- An earlier push time stays when the viewer removes their own fix with a force-push (designer's call).
- With no earlier entry, only the current commits are known. This happens at the first sync after login, after the app discards its snapshot file, and when a pull request leaves the snapshot and returns. A rewrite by someone else before that sync leaves the earlier answer unknown.
- A commit with an unlinked author email never counts. The viewer can reply in a thread to answer that thread or write a top-level comment to answer top-level comments and change requests.
- Commit times depend on the clock of the machine that made the commit.
- The app cannot see a qualifying commit older than the last 100 commits on the pull request.[^review-summaries]

# Review follow-up

A reply awaits the viewer when an unresolved thread contains a comment by the viewer and ends with a comment from another human.[^issue-322] The same bot settings apply as for unanswered activity. A personal review request takes precedence over a reply (designer's call).

If the viewer has submitted a review, only comments newer than that review qualify. An approval, a request for changes, or a comment review answers every thread whose last comment predates the review (designer's call).

# Standing approvals

A standing approval is a reviewer's latest opinion when that opinion is an approval. If a reviewer approves and later requests changes, their approval no longer stands. When a reviewer's approval and change request carry the same time, the change request is the latest (designer's call).

If any reviewer's latest opinion requests changes and is newer than both the viewer's latest top-level comment and the viewer's latest push, the pull request goes to "Reply or fix" even if another reviewer approved it.

# Badge count

The badge counts all pull requests in the "To do" tab of the [panel](../ui/panel.md), regardless of the search query. Every other pull request with a category appears in "Watching". A pull request in a muted repository keeps its category and is never counted.[^design-session] Pull requests inside a group are counted one by one. When the count is zero, the tray icon shows no number. [Tray icon](../ui/tray-icon.md) defines the display.

# When a row disappears

| Category | What happens on GitHub | Result |
|---|---|---|
| Reply or fix | The viewer posts a top-level comment, replies in a review thread, or pushes a [commit that counts](#the-viewers-latest-push) and is newer than the comment or review | Once no unanswered activity remains, the row moves to "Approved" if an approval stands. Otherwise it stays in "Reply or fix" while a blocker applies and disappears when none does. |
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
[^review-summaries]: User decisions on review summaries, change requests and the viewer's latest push, 2026-12-31
[^issue-359]: Checks on GitHub behavior, issue #359
[^issue-370]: Keep the viewer's answer when someone else rewrites their commits, issue #370
[^future-commit]: User decision during the review of pull request #371, 2026-12-31
