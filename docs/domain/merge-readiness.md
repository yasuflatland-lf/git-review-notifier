---
type: Domain Rule
title: Merge readiness
description: Blockers before approval and how the app decides whether an approved pull request can merge.
tags: [domain, merge, checks]
generated: { by: "codex/gpt-6.3-astra", at: "2027-01-01T01:15:56Z" }
sources:
  - id: row-summary
    resource: Design session with the user (2027-01-01)
    title: Pull request summaries and details
  - id: issue-321
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/321
    title: Show failed checks and conflicts on the viewer's pull requests before approval
  - id: gh-commits
    resource: https://docs.github.com/en/graphql/reference/commits
    title: GitHub GraphQL API reference, Commits
  - id: design-session
    resource: Design session with the user (2026-12-29)
    title: User decisions from the design session
  - id: gh-graphql-pulls
    resource: https://docs.github.com/en/graphql/reference/pulls
    title: GitHub GraphQL API reference, Pulls
---

Merge readiness describes whether a pull request can be merged now. The [panel](../ui/panel.md#status-line) shows it for approved pull requests and personal and team review requests. On a "Reply or fix" row with a standing approval, it shows only a blocked result.[^row-summary] It has three values. The user decided that the app announces an approval as soon as one arrives and, when GitHub does not consider the pull request mergeable, shows the reason too.[^design-session]

| Value | Meaning | Counted |
|---|---|---|
| Ready | GitHub considers the pull request mergeable | Yes |
| Blocked | Stopped by a reason the viewer can fix (a blocker) | Yes |
| Waiting | Stopped by a reason the viewer cannot fix (a wait reason) | No |

The count column applies only to the "Approved" category of the [attention rules](attention.md). In that category, blocked pull requests are counted because the viewer acts next. Waiting pull requests depend on someone else's approval or on checks finishing, so they are shown and left out of the count.

# Blockers before approval

On the viewer's pull requests without a standing approval, the app looks for conflicts and failed checks. Drafts are exempt.[^issue-321] A branch being out of date alone does not call for action before approval (designer's call).

Use the conflict from the evaluated merge readiness, including a conflict carried over while GitHub computes the merge state. Count any failing rollup with at least one failed check, whatever the detailed merge state, including `UNSTABLE`, `BLOCKED` and `DIRTY`.[^issue-321] Use the current rollup even when the app reuses the previous merge readiness.

Show conflicts first, then failed checks. The [blockers table](#blockers) gives the wording and click targets. Once an approval stands, only the normal merge readiness rules below apply.

# Order of evaluation

The app reads five things from GitHub: whether the pull request conflicts, its detailed merge state, the overall review decision, the check rollup, and whether it is a draft.[^gh-graphql-pulls] Evaluate them in this order.

1. If the conflict state or the detailed merge state is still being computed (`UNKNOWN`), reuse the value from the previous sync. With no previous value, the result is waiting (computing). This keeps the value from flipping between syncs and firing notifications.
2. Collect blockers. With one or more, the result is blocked and carries all of them.
3. Collect wait reasons. With one or more, the result is waiting and carries all of them.
4. With neither, the result is ready.

# Check rollup

GitHub reports `StatusCheckRollup.state` as a `StatusState` with five possible values.[^gh-commits] The app treats `SUCCESS` as passing, `PENDING` and `EXPECTED` as pending, and `FAILURE` and `ERROR` as failing (designer's call). A missing rollup means there are no checks (designer's call).

A check run fails if it concludes with `ACTION_REQUIRED`, `CANCELLED`, `FAILURE`, `STALE`, `STARTUP_FAILURE` or `TIMED_OUT`, and a status context fails in `FAILURE` or `ERROR` (designer's call). If the rollup is failing but the app finds no failed check, it treats the rollup as a [value it cannot convert](../architecture/github-integration.md#fields-read-from-a-pull-request) (designer's call).

# Blockers

| Blocker | Condition | Shown as | On click |
|---|---|---|---|
| Conflict | The conflict state is `CONFLICTING`, or the detailed merge state is `DIRTY` | Conflicts | Opens the pull request |
| Failed checks | The check rollup has failed and the detailed merge state is `BLOCKED` | Checks failed: the names of the failed checks | Opens the first failed check. A check whose result page is on another host opens the pull request's checks tab. |
| Behind base | The detailed merge state is `BEHIND` | Branch out of date | Opens the pull request |

When several apply, show them all in the order of this table. List up to three failed check names and write "and n more" for the others.

# Wait reasons

| Wait reason | Condition | Shown as |
|---|---|---|
| More approvals needed | The overall review decision is `REVIEW_REQUIRED` | Needs more approvals |
| Checks running | The check rollup is pending | Checks running |
| Draft | The pull request is a draft, or the detailed merge state is `DRAFT` (designer's call) | Draft |
| Unknown | The detailed merge state is `BLOCKED` and nothing above applies | GitHub is blocking the merge |

# A note on "ready"

When the detailed merge state is `UNSTABLE`, GitHub considers the pull request mergeable while some commit status is not passing.[^gh-graphql-pulls] The result is ready, with the note "a non-required check failed".

[^design-session]: User decisions from the design session
[^gh-graphql-pulls]: GitHub GraphQL API reference, Pulls
[^gh-commits]: GitHub GraphQL API reference, Commits
[^issue-321]: Blockers before approval, issue #321

[^row-summary]: Design session with the user (2027-01-01)
