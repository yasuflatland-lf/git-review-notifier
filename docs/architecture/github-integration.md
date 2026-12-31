---
type: Integration
title: GitHub integration
description: The fields fetched, authentication, token storage, and what to swap when another host is added.
tags: [architecture, github, graphql, auth, oauth]
generated: { by: "codex/gpt-6.3-astra", at: "2026-12-31T15:46:20Z" }
sources:
  - id: issue-401
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/401
    title: "[30/50] Map access scopes to GitHub scope names in one place"
  - id: issue-399
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/399
    title: Add the Excerpt value object
  - id: issue-398
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/398
    title: Move failed check classification and push retention into the domain
  - id: issue-397
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/397
    title: Move thread participation and seen identifiers into the domain
  - id: issue-363
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/363
    title: Use the publication time for review thread comments
  - id: issue-361
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/361
    title: Count only the viewer's own commits as their latest push
  - id: review-summaries
    resource: Design session with the user (2026-12-31)
    title: User decisions on review summaries, change requests and the viewer's latest push
  - id: github-checks
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/359
    title: Checks on scratch pull requests run on 2026-12-31
  - id: issue-325
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/325
    title: Look up pull requests that left the snapshot on GitHub
  - id: issue-323
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/323
    title: Fetch the open pull requests the viewer reviewed
  - id: issue-318
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/318
    title: Model review threads as a value object and store the viewer's latest review
  - id: gh-commits
    resource: https://docs.github.com/en/graphql/reference/commits
    title: GitHub GraphQL API reference, Commits
  - id: gh-search
    resource: https://docs.github.com/en/search-github/searching-on-github/searching-issues-and-pull-requests
    title: Searching issues and pull requests
  - id: design-session
    resource: Design session with the user (2026-12-29)
    title: User decisions from the design session
  - id: log-out-failure
    resource: Session with the user (2026-12-30)
    title: Session with the user (2026-12-30)
  - id: gh-graphql-pulls
    resource: https://docs.github.com/en/graphql/reference/pulls
    title: GitHub GraphQL API reference, Pulls
  - id: gh-oauth-authorizing
    resource: https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps
    title: GitHub Docs, Authorizing OAuth apps
  - id: gh-oauth-scopes
    resource: https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/scopes-for-oauth-apps
    title: GitHub Docs, Scopes for OAuth apps
  - id: ghes-graphql
    resource: https://docs.github.com/en/enterprise-server@latest/graphql/guides/forming-calls-with-graphql
    title: GitHub Enterprise Server Docs, Forming calls with GraphQL
  - id: gitify-source
    resource: https://github.com/gitify-app/gitify
    title: Gitify source code
---

This document defines what the infrastructure layer exchanges with GitHub. The ports table in [Layers](layers.md) shows where it fits, and [Sync strategy](sync-strategy.md) covers how a fetch proceeds.

# Fetching

The app uses GitHub's GraphQL API. On github.com the endpoint is `https://api.github.com/graphql`.

## Which pull requests

| Set | Search query |
|---|---|
| Open pull requests the viewer wrote | `is:pr is:open author:@me archived:false sort:updated-desc` |
| Open pull requests with a review requested from the viewer | `is:pr is:open review-requested:@me archived:false sort:updated-desc` |
| Open pull requests by others that the viewer reviewed | `is:pr is:open reviewed-by:@me -author:@me archived:false sort:updated-desc` |

All three searches use `sort:updated-desc` to return the most recently updated pull requests first (designer's call). All three exclude archived repositories. `author:@me` selects the viewer's own pull requests. `review-requested:@me` includes requests to the viewer and to teams the viewer belongs to. GitHub removes the request from the results after review. The app needs both kinds of request, so it skips the direct-only qualifier `user-review-requested:@me`.[^gh-search]

`reviewed-by:@me` selects pull requests the viewer has reviewed. `-author:@me` leaves out the viewer's own pull requests.[^gh-search][^issue-323]

The list query also reads the viewer's login, and the snapshot records that login as its viewer.

## Fields read from a pull request

The official reference lists every field below.[^gh-graphql-pulls]

| Field | Used for |
|---|---|
| `state` | The app leaves out pull requests closed or merged between search and summary lookup, even if another field has an error (designer's call). |
| `url`, `title`, `isDraft`, `updatedAt` | Row display, open targets, change detection |
| `reviewRequests` and its `requestedReviewer` | Personal request or team request. Both `Team` and `EnterpriseTeam` count as teams (designer's call). The app reads the reviewer's type and, for a user, the login. |
| `latestOpinionatedReviews` | Each reviewer's latest opinion (approval or change request) |
| `reviewDecision` | The overall review decision: `APPROVED`, `CHANGES_REQUESTED`, `REVIEW_REQUIRED` |
| `mergeable` | Conflict state: `MERGEABLE`, `CONFLICTING`, `UNKNOWN` |
| `mergeStateStatus` | Detailed merge state: `CLEAN`, `HAS_HOOKS`, `UNSTABLE`, `BLOCKED`, `BEHIND`, `DIRTY`, `DRAFT`, `UNKNOWN` |
| `recentCommits: commits(last: 100)` with `committedDate`, `committedViaWeb`, `author { user { login } }`, `committer { user { login } }` and `parents { totalCount }` | Inputs to the viewer's latest push.[^gh-commits] [^issue-361] |
| `statusCheckRollup` on `commits(last: 1)` | The rollup state and individual checks. [Merge readiness](../domain/merge-readiness.md) maps all five states.[^gh-commits] |
| `totalCommentsCount` | Change detection through `DiscussionCounts`. A null value counts as zero. |
| `reviewThreads(last: 100)` with `isResolved` | The count of unresolved threads for `DiscussionCounts` (designer's call) |
| `viewerLatestReview { state submittedAt }` | The submission time of the viewer's latest review. The app leaves it unset if the review is absent, pending or has no submission time.[^issue-318] |
| `comments(last: 10)` on each review thread, including `state`, `createdAt`, `publishedAt`, author login and `replyTo { state author { login } }` | The app selects the last comment whose state is not `PENDING`. A thread with only pending drafts contributes no comment (designer's call). |
| `comments(last: 100)` | Comments in the pull request conversation |
| `summaryReviews: reviews(last: 100, states: [COMMENTED])` | Review summaries. The app reads `id`, `bodyText`, `submittedAt`, `url` and the author's `__typename`, `login` and `avatarUrl`. |
| `url` on a review comment | A link straight to the comment |

The app does not read a team's name or members. Whether team data is readable with the `repo` scope alone is unconfirmed, and the `read:org` scope may be required. A requested reviewer that is a team, or that comes back empty because the token cannot see it, is treated as "not the viewer", and the row reads "Review requested from your team". The user decided against requesting `read:org` in the first version, so a row does not name the team.[^design-session]

The viewer took part if they wrote any of the last ten comments or a comment referenced by `replyTo`. The app checks each comment's own state and ignores pending drafts.[^issue-318] In the threads the project checked, every reply pointed to the first comment through `replyTo`, even when it fell outside the last ten. The detail query costs one point per pull request.

The app uses a thread comment's `publishedAt` when available and `createdAt` otherwise.[^issue-363] In check 2, the `createdAt` of a drafted comment was the drafting time, and `publishedAt` matched the time the review was submitted.[^github-checks] With the publication time, a commit made while the comment was still a draft does not count as an answer to it. In an unresolved thread the viewer took part in, a comment drafted before the viewer's review and published afterward counts as a [reply awaiting the viewer](../domain/attention.md#review-follow-up).

The snapshot records the selected comment's identifier as seen for every fetched thread, including resolved threads. Only unresolved threads supply comments for display. Reopening a thread without a new comment therefore produces no reply event (designer's call).

The infrastructure layer stores review summaries as top-level comments.[^review-summaries] Only `COMMENTED` reviews qualify. GitHub allows filtering `PullRequest.reviews` only by `states` and `author`.[^gh-graphql-pulls] The app skips reviews with blank or whitespace-only text, no author or no submission time (designer's call). A thread reply can create an empty review.[^github-checks] Such reviews take up places among the last 100 comment reviews, so the app misses any summary outside that window (designer's call).

The app uses the review's node ID, reviewer, submission time and URL for the comment. It sorts the combined list by time, placing conversation comments first on ties (designer's call). On other people's pull requests, no attention or event rule reads these comments. A bot that wrote one still appears among the bots in settings (designer's call).

The app drops comments and reviews by deleted accounts and attributes their pull requests to `ghost` (designer's call).

The domain computes [the viewer's latest push](../domain/attention.md#the-viewers-latest-push) from the branch commits. The snapshot keeps only the resulting time.[^issue-361]

The domain builds an [`Excerpt`](../domain/value-objects.md) from the first 200 characters of `bodyText` after collapsing whitespace to single spaces (designer's call).[^issue-399]

The infrastructure layer converts values from GitHub into [Value objects](../domain/value-objects.md). The domain selects the last submitted comment, determines whether the viewer took part in the thread and records which comment and review identifiers the pull request has seen.[^issue-397] It also decides [which checks failed](../domain/merge-readiness.md#check-rollup) and determines the viewer's latest push from the current commits and the previous snapshot.[^issue-398] When a summary or detail value cannot be converted (an unknown enum value, for example), that pull request keeps its previous state for the sync and the problem is logged. A requested reviewer or a check whose type the app does not know is skipped and logged, and the rest of the pull request is read (designer's call).

## Pull requests missing from the new snapshot

The app looks up missing pull requests by repository owner, repository name and pull request number.[^issue-325] Each pull request has its own alias for `repository(owner:, name:) { pullRequest(number:) }`. The app passes all three values as GraphQL variables. Each batch also reads `rateLimit { cost remaining resetAt }`.

| Field | How the app uses it |
|---|---|
| `state` | `MERGED` and `CLOSED` give the departure outcome. An `OPEN` pull request has no departure. |
| `closedAt` | The app sorts departures across all batches by close time, newest first (designer's call). |
| `mergedBy { __typename login }` | Identifies the person or bot that merged the pull request. |
| `timelineItems(last: 1, itemTypes: CLOSED_EVENT)` | For a close without merging, the app reads `actor { __typename login }` from the last `ClosedEvent` in `nodes`. |

A null merger, a null actor or an empty list of close events leaves the actor unknown. A merge queue can return a bot or no merger.[^issue-325]

The app logs a warning and skips a pull request if its repository or pull request is inaccessible, a field has an error or a value cannot be read. A failed request yields no departures for that batch. The app logs the failure and continues with the next batch.[^issue-325]

# Observed GitHub behavior

These checks compared the review, comment and commit fields GitHub returned on scratch pull requests. One account ran all five checks and authored every pull request.[^github-checks]

| Check | What was done | Result | Date | Status |
|---|---|---|---|---|
| 1 | The pull request author submitted a summary-only `COMMENT` review on each of two pull requests. | In both trials, the read right after submission still showed the old value of `updatedAt`. The reads about 30 seconds after submission in the first trial and 90 seconds after submission in the second showed the review's `submittedAt` as `updatedAt`. `totalCommentsCount` stayed at 1 through the last reads about 130 and 300 seconds after submission, respectively. In the first trial, that one comment came from a bot before the review. After a line comment followed each summary-only review, the count on both pull requests exceeded the combined number of issue and review comments by one. On the pull request without a summary-only review, the count matched that number. GitHub appears to count the summary later (inferred). | 2026-12-31 | timestamps and counts observed, later inclusion of the summary inferred |
| 2 | The author drafted a line comment in a pending review, then submitted the review. | The comment's `createdAt` and `draftedAt` both recorded the drafting time, 07:14:20Z. Its `publishedAt` matched the review's `submittedAt`, 07:17:14Z. The review's own `publishedAt` matched its creation time, 07:14:19Z. | 2026-12-31 | observed |
| 3 | The author first pushed a commit to the base branch, then ran `updatePullRequestBranch` with `REBASE` on two pull requests and `MERGE` on a third. The original commits on the second pull request had a committer with no linked account. The author rewrote two more branches locally, amending a commit on one and rebasing the other, then force-pushed both pull request branches. | In both GitHub rebases, each rewritten commit listed the pull request author as both author and committer, had one parent and had `committedViaWeb: false`. A rebase by another person would likely list that person as committer and still report `committedViaWeb: false` (inferred). The table below shows the results for the merge, amend and local rebase. | 2026-12-31 | observed for the author's runs, inferred for another person's rebase |
| 4 | The same account wrote a suggestion and pressed "Commit suggestion" on GitHub. | GitHub listed that account as author. The committer was named `GitHub` with no linked account. The commit had one parent and `committedViaWeb: true`. | 2026-12-31 | observed |
| 5 | The author replied in the thread from check 2 with `addPullRequestReviewThreadReply`. | `reviews(last: 10)` gained a `COMMENTED` review with empty `bodyText`. | 2026-12-31 | observed |

The following commits from checks 3 and 4 all linked `author.user` to the pull request author. Each rewrite preserved `authoredDate` and changed `committedDate`. Commits that a step did not rewrite kept all the fields listed here. Times are in UTC on the check date.[^github-checks]

| Commit | `committer.user` | Committer name and email | `committedViaWeb` | Parents | `authoredDate` | `committedDate` |
|---|---|---|---|---|---|---|
| Update branch with rebase, both commits in the first run | Account that ran the mutation | The account's name and email address | false | 1 | 07:09:37 | 07:16:16 |
| Update branch with rebase, both commits in the second run | Account that ran the mutation | The account's name and email address | false | 1 | 07:29:40 | 07:30:27 |
| Update branch with merge, new merge commit | None | `GitHub`, `noreply@github.com` | true | 2 | 07:16:18 | 07:16:18 |
| Local amend and force-push, amended commit | Account that amended the commit | The account's name and email address | false | 1 | 07:09:49 | 07:15:18 |
| Local rebase and force-push, both commits | Account that rebased the branch | The account's name and email address | false | 1 | 07:09:56 | 07:15:20 |
| Commit suggestion, new commit | None | `GitHub`, `noreply@github.com` | true | 1 | 07:29:24 | 07:29:24 |

# Authentication

## Method

The main login method is the OAuth app device flow.[^design-session] The viewer types a code the app displays into the browser, and the app polls GitHub until access is granted. This flow needs no client secret in the app.[^gh-oauth-authorizing]

| Step | Endpoint |
|---|---|
| Get the codes | `POST https://github.com/login/device/code` |
| Where the viewer enters the code | `https://github.com/login/device` |
| Poll for approval and receive the token | `POST https://github.com/login/oauth/access_token` |

The app polls at the interval GitHub returns. On a "slow down" response it adds five seconds to the interval.[^gh-oauth-authorizing]

The user registers the OAuth app on GitHub and passes its client ID to the build as configuration. The device flow must be enabled in the OAuth app's settings.[^gh-oauth-authorizing]

## Permissions

Only the authentication adapter maps access scopes to GitHub scope names and builds the token page URL. The login screen gets both through the `Authentication` port.[^issue-401]

| Viewer's choice | Scope requested | What is visible |
|---|---|---|
| Include private repositories (default) | `repo` | Public and private repositories |
| Public repositories only | `public_repo` | Public repositories |

`repo` grants both read and write access to private repositories.[^gh-oauth-scopes] OAuth apps have no read-only scope for them. The user chose an OAuth app knowing this.[^design-session] The app makes no call that writes.

If GitHub grants neither scope, the app treats the device login as denied (designer's call).

The two-tier choice follows Gitify, an app of the same kind.[^gitify-source] Gitify also requests the notifications scope. This app does not read the notification inbox and does not request it.

## Token expiry

OAuth apps registered on GitHub from January 5, 2027 receive expiring tokens only. The access token lasts eight hours, and the refresh token expires after six months without use.[^gh-oauth-authorizing] The authentication code therefore does three things.

- It stores both the access token and the refresh token.
- It uses the refresh token to renew an access token when it expires within five minutes or a call fails authentication (designer's call). If the renewal response omits `scope` or returns an empty string or only whitespace, the app keeps the scope of the stored credentials (designer's call). The app stores the renewed tokens only while the stored ones are still those it renewed, so a logout or a new login made during a renewal stands (designer's call).
- If GitHub rejects the refresh token, the app asks the viewer to log in again. A renewal that fails because the network or GitHub is unavailable is reported as that failure and does not ask for a new login (designer's call).

## Logging in with a token

As a second method the viewer can paste a classic personal access token they created themselves, with the `repo` or `public_repo` scope. Fine-grained tokens are not supported in the first version: each one covers a single owner, so one token cannot show pull requests across organizations. It serves viewers whose organization has not approved the OAuth app. The app checks a pasted token by fetching the viewer's profile once and reading the scopes GitHub reports for the token. It stores the token when one of the two scopes is present. If neither scope is present, the app reports that `public_repo` is missing (designer's call). Pasted tokens are not renewed automatically.

## Kinds of login method

A login method is a kind. The first version has two: the built-in OAuth app and a pasted token. Gitify has two more, the viewer's own OAuth app and the `gh` CLI login.[^gitify-source] The first version builds neither.

# Storing tokens

Tokens are kept in the OS credential store. They are never written to the settings file, the snapshot, or logs. They are stored per account. Logging in as a different account deletes the previous account's tokens and snapshot and keeps its settings (designer's call). The app reaches the store through the `keyring` crate.

The app uses the service name `git-review-notifier` and keeps one entry per host and login (designer's call).

The app tries to delete tokens up to three times (designer's call). If the deletion at Log out still fails, the viewer stays logged in and Log out reports a failure.[^log-out-failure]

If the deletion of the previous account's tokens still fails after a login as a different account, the login completes and the app logs a warning (designer's call).

A login that fails leaves the stored tokens and the current account as they were (designer's call).

# Adding another host

Supporting GitHub Enterprise means replacing the code that derives these from the host.[^design-session]

| Derived value | github.com | GitHub Enterprise Server |
|---|---|---|
| GraphQL API | `https://api.github.com/graphql` | `https://HOSTNAME/api/graphql`[^ghes-graphql] |
| Authentication endpoints | `https://github.com/login/...` | Unconfirmed |
| Host accepted for open targets | `github.com` | That hostname |

[^design-session]: User decisions from the design session
[^log-out-failure]: Session with the user (2026-12-30)
[^gh-graphql-pulls]: GitHub GraphQL API reference, Pulls
[^gh-oauth-authorizing]: GitHub Docs, Authorizing OAuth apps
[^gh-oauth-scopes]: GitHub Docs, Scopes for OAuth apps
[^ghes-graphql]: GitHub Enterprise Server Docs, Forming calls with GraphQL
[^gitify-source]: Gitify source code
[^gh-search]: Searching issues and pull requests
[^gh-commits]: GitHub GraphQL API reference, Commits
[^issue-318]: Review thread and snapshot fields, issue #318
[^issue-323]: Fetch the open pull requests the viewer reviewed, issue #323
[^issue-325]: Look up pull requests that left the snapshot on GitHub, issue #325
[^issue-363]: Use the publication time for review thread comments, issue #363
[^issue-361]: Count only the viewer's own commits as their latest push, issue #361
[^github-checks]: Checks on scratch pull requests run on 2026-12-31, issue #359
[^review-summaries]: User decisions on review summaries, change requests and the viewer's latest push, 2026-12-31
[^issue-397]: Move thread participation and seen identifiers into the domain, issue #397
[^issue-398]: Move failed check classification and push retention into the domain, issue #398
[^issue-399]: Add the `Excerpt` value object, issue #399
[^issue-401]: User decision on access scopes, 2026-12-31, issue #401
