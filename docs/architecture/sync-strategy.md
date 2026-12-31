---
type: Architecture Decision
title: Sync strategy
description: How the app learns about activity on GitHub, with the fetch interval, the fetch steps, and failure handling.
tags: [architecture, sync, polling, rate-limit]
generated: { by: "codex/gpt-6.3-astra", at: "2026-12-31T15:46:20Z" }
sources:
  - id: issue-399
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/399
    title: Add the Excerpt value object
  - id: issue-379
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/379
    title: Move the network check behind a port
  - id: issue-325
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/325
    title: Look up pull requests that left the snapshot on GitHub
  - id: query-costs
    resource: Project measurements from read-only queries against the GitHub GraphQL API (2026-12-31)
    title: GitHub GraphQL query costs
  - id: issue-323
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/323
    title: Fetch the open pull requests the viewer reviewed
  - id: issue-362
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/362
    title: Treat a review summary as a top-level comment
  - id: design-session
    resource: Design session with the user (2026-12-29)
    title: User decisions from the design session
  - id: gh-graphql-limits
    resource: https://docs.github.com/en/graphql/overview/rate-limits-and-query-limits-for-the-graphql-api
    title: GitHub Docs, Rate limits and query limits for the GraphQL API
  - id: gh-rest-notifications
    resource: https://docs.github.com/en/rest/activity/notifications
    title: GitHub Docs, REST API endpoints for notifications
---

GitHub has no way to push activity to a desktop app, so the app asks GitHub on a timer. This document records what it asks for and how each fetch proceeds.

# The chosen approach

About once a minute the app fetches the state of the open pull requests that involve the viewer and compares it with the previous state to derive [Activity events](../domain/activity-events.md).[^design-session]

# Alternatives considered

| Option | What it does | Advantage | Drawback | Outcome |
|---|---|---|---|---|
| A. Fetch pull request state every time | Fetches the state of open pull requests in one pass and compares it with the previous state | Shows approvals, replies, check results, and conflicts. One source of truth. | Fetches even when nothing changed | Chosen |
| B. Watch the GitHub notification inbox | Fetches a pull request's details only when the inbox changes | Costs no rate limit when nothing changed[^gh-rest-notifications] | Check results and conflicts never reach the inbox. It depends on the viewer's GitHub notification settings. Only some token types work.[^gh-rest-notifications] | Rejected |
| C. Notice with B, confirm with A | Polls the inbox about every minute and pull request state about every five minutes | Uses the least rate limit | Two sources that can disagree. Check results and conflicts arrive up to five minutes late. | Rejected |
| D. Receive pushes through a relay server | A server receives GitHub's webhooks and forwards them to the app | No delay | Needs a server to run and setup on the organization's side | Rejected |

A was chosen because the screens are made of pull request state: whose turn it is, and what is blocking the merge. B cannot show the blockers defined in [Merge readiness](../domain/merge-readiness.md). The app can move from A to C later if rate limit use becomes a problem.

# Fetch steps

One sync fetches in three steps.

| Step | Covers | Fields | Purpose |
|---|---|---|---|
| 1. List | Open pull requests the viewer wrote, those with a review requested from the viewer, and those by others that the viewer reviewed[^issue-323] | Title, author, update time, draft or not, review request targets, each reviewer's latest opinion, the inputs to merge readiness, the last 100 branch commits, comment and thread counts | Detects change cheaply and supplies most of each row |
| 2. Detail | New pull requests, those with a changed update time or discussion counts, and those whose checks started failing | Up to 10 recent comments per thread, the last 100 conversation comments, the last 100 `COMMENTED` reviews, names and URLs of failed checks | Supplies comment text and open targets |
| 3. Departure lookup | Pull requests missing from the new snapshot[^issue-325] | State, close time, merger and last closing actor | Confirms which pull requests were merged or closed |

Step 1 runs three ID searches in one query. Each returns up to 100 pull requests, most recently updated first. [Panel](../ui/panel.md) says what is shown beyond that. The app removes duplicate IDs and fetches summaries in batches of 20, one batch at a time. On 2026-12-29, a single query asking for `mergeStateStatus` on 100 search results returned HTTP 502. GitHub ends requests that take more than 10 seconds and returns HTTP 502 or 504.[^gh-graphql-limits] [GitHub integration](github-integration.md) gives the exact field names.

The app compares only snapshots for the same account. A change in the number of unresolved threads counts even if nobody adds a comment (designer's call). Step 2 also runs when the previous entry lacks discussion counts or the checks start failing, since the rollup can change without a new update time (designer's call). Otherwise the app reuses the previous comments and any failed checks that still apply.

Step 3 compares the previous snapshot for this account with the snapshot after step 2. A summary that returned `MERGED` or `CLOSED` leaves the pull request missing. An entry kept after a failed refresh stays in the snapshot. The app looks up missing references in batches of 20, one batch at a time. It sends no request when nothing left the snapshot.[^issue-325]

A pull request may have dropped out of the newest 100 results.[^issue-325] For each search that reached 100, the cutoff is the oldest `updatedAt` among the summaries for IDs that search returned (designer's call). The app uses the previous entry to decide which searches could have included it (designer's call).

| Previous entry | Possible searches |
|---|---|
| The viewer wrote it | Authored |
| Another author, review requests only | Requested |
| Another author, viewer review time only | Reviewed |
| Another author, both signals or neither | Requested and reviewed |

The app skips the lookup only if every possible search reached 100 and the previous update time is strictly earlier than each cutoff. A tie or a missing cutoff leaves the pull request eligible for lookup (designer's call).

The split reduces rate limit use. GitHub charges a query by the number of items it could return.[^gh-graphql-limits] Asking for threads and comments on every pull request each time would spend a large share of the limit even when nothing changed.

# Triggers

| Trigger | Result |
|---|---|
| 60 seconds after the previous sync finished | Sync |
| Wake from sleep, or the network returning | Sync at once |
| The panel opens | Sync if the previous sync was 15 or more seconds ago |
| "Refresh" | Sync at once |
| Another trigger during a sync | Ignored. One sync runs at a time. |

If a fetch finishes after the viewer logs out or logs in again, the app discards the result without saving anything, sending notifications, or changing the schedule for the new login.

Opening the panel starts a sync if no sync has finished yet or the clock has moved back to before the last sync finished (designer's call). While the app waits for the rate limit to reset, opening the panel does not start a sync (designer's call).

The app checks the wall clock once a second. A jump of more than ten seconds in either direction counts as a wake from sleep (designer's call).

Each tick also checks for an IPv4 or IPv6 route. The sync loop asks the [`NetworkProbe` port](layers.md#ports) whether either route is usable.[^issue-379] The app connects a UDP socket to a documentation address (`192.0.2.1:9` or `[2001:db8::1]:9`) without sending a packet. It ignores loopback, link-local and unspecified local addresses. A change from no usable route to at least one counts as the network returning (designer's call).

The interval values (60 seconds, 15 seconds) are not exposed as settings.

# Rate limit estimate

GitHub allows 5,000 points per hour and 2,000 points per minute.[^gh-graphql-limits] A query costs the number of items it could return divided by 100.[^gh-graphql-limits]

The builder measures the real cost of the queries from the usage figure GitHub returns with each response. The app logs each query's cost at debug level.

If a sync after the first one costs more than 20 points, reduce the number of items requested (designer's call). At 20 points a sync, an hour costs 1,200 points, a quarter of the limit.

On 2026-12-31, GitHub reported one point for the list query with all three searches and one point per summary batch when the summary query read only the last commit. The detail query with `summaryReviews` cost one point both with `rateLimit(dryRun: true)` and on real runs that included pull requests with review summaries. A batch of 20 aliased departure lookups also cost one point in a dry run and a real run.[^query-costs]

The totals below exclude departures and sum the dry-run costs for the same account with and without the search for reviewed pull requests.[^query-costs]

| Searches | Unique pull requests | First sync | No changes | One changed pull request |
|---|---|---|---|---|
| All three | 72 | 77 points | 5 points | 6 points |
| Authored and requested only | 62 | 67 points | 5 points | 6 points |

Both cases need one list query and four summary batches. The first sync also fetches details for every pull request, so it can exceed the budget. Both later syncs stayed within budget, so the search for reviewed pull requests keeps the limit of 100.[^issue-323]

In a separate measurement on 2026-12-31, the summary query read up to 100 commits per pull request and the check rollup for the last commit only. With `rateLimit(dryRun: true)`, a batch of 20 cost one point, the same as with the single-commit query. The three searches found 69 unique pull requests. Each of the four live summary batches cost one point and took 1.5 to 5.0 seconds. None returned errors or HTTP 502 or 504.[^query-costs] The app keeps the limit of 100 commits per pull request.

Step 1 covers at most 300 distinct pull requests. One list query and 15 summary batches cost 16 points at the measured rates. Step 3 adds no points when no pull requests leave the snapshot. Each batch of up to 20 lookups costs one point, for a maximum of 15 points if all 300 previous entries need a lookup.

# Failure handling

A step 3 failure, including a rate limit or connection failure, affects only that batch. The sync succeeds without those departures and the missing entries stay out of the snapshot.[^issue-325] The following rules apply to steps 1 and 2.

The app leaves out pull requests the token cannot read and fails the sync for any other incomplete list result (designer's call).

A failed connection stops the sync as a network failure. A timeout, a dropped connection after the request starts, or a cut response counts as GitHub failing that request (designer's call).

If GitHub fails every detail request, the sync fails unless exactly one request failed and a previous snapshot exists for this account (designer's call). A sync that needs no details can succeed.

| Failure | Result |
|---|---|
| Network failure, or GitHub failing | The wait before the next sync doubles: 60, 120, 240 seconds, up to 15 minutes. A success resets it to 60 seconds. |
| Rate limit reached | The app waits until the reported reset time unless GitHub specifies a delay in `Retry-After`. For HTTP 429 without `Retry-After`, it waits one minute unless the quota is exhausted and GitHub supplies a reset time (designer's call). |
| Authentication failure | The app tries one token renewal. If the app renewed the token at the start of the same sync because it was about to expire, that counts as the one renewal (designer's call). If GitHub rejects the refresh token or the renewed access token, sync stops and the app asks the viewer to log in again. Rejection of the renewed access token counts as revocation. Network and GitHub outages during renewal follow the network failure rule above, as described in [GitHub integration](github-integration.md) (designer's call). |
| The fetched snapshot belongs to a different account | The app discards the result and treats the sync as a GitHub failure (designer's call). |
| Individual detail requests fail but the sync succeeds | The app keeps previous entries, omits new pull requests whose details failed, and updates the others. |

A sync that stops without a result because of a fault in the app counts as GitHub failing (designer's call).

If the reset time GitHub reports is at or before the current time, the next timed sync is 60 seconds later (designer's call). A network or GitHub failure during a rate limit wait does not end the wait (designer's call). The next timed sync runs when the rate limit resets or the doubled wait ends, whichever comes later (designer's call).

After a login failure, the app schedules no timer but still accepts triggers (designer's call).

[First run and login](../ui/onboarding.md) defines the messages. A failed sync does not replace the snapshot. Comparing against a partial result would report pull requests as gone when they are still open.

# Saving the snapshot

After each successful sync the snapshot is written to a file. The first sync after a restart compares against the saved snapshot. "Absence" in [Activity events](../domain/activity-events.md) covers the cases where no snapshot exists or five or more minutes have passed.

Each account has a JSON snapshot file with format version 3 (designer's call).[^issue-362] Version 2 has the same fields but lacks review summaries. Reusing its comments would hide existing summaries on unchanged pull requests and announce past summaries as new on changed pull requests.

A stored excerpt is rebuilt as an `Excerpt` on load, so longer stored text is cut to 200 characters (designer's call).[^issue-399]

If the app cannot read or validate the file or does not recognize its version, it logs a warning and proceeds without a saved snapshot (designer's call).

[^design-session]: User decisions from the design session
[^gh-graphql-limits]: GitHub Docs, Rate limits and query limits for the GraphQL API
[^gh-rest-notifications]: GitHub Docs, REST API endpoints for notifications
[^issue-362]: Treat a review summary as a top-level comment, issue #362
[^issue-323]: Fetch the open pull requests the viewer reviewed, issue #323
[^query-costs]: The project measured query costs on 2026-12-31 using read-only GitHub GraphQL queries. The project also ran the detail, summary and departure queries without `dryRun` to confirm their costs.
[^issue-325]: Look up pull requests that left the snapshot on GitHub, issue #325
[^issue-379]: Move the network check behind a port, issue #379
[^issue-399]: Add the `Excerpt` value object, issue #399
